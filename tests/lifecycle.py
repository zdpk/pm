"""Exercise real CLI/daemon/process groups; never use the user's PM state."""
import json, os, pathlib, signal, socket, subprocess, sys, tempfile, time

binary = sys.argv[1]
def wait(check, timeout=15):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        value = check()
        if value: return value
        time.sleep(.04)
    raise AssertionError('condition timed out')
def alive(pid):
    p = subprocess.run(['ps', '-p', str(pid), '-o', 'stat='], capture_output=True, text=True)
    return p.returncode == 0 and p.stdout.strip() and not p.stdout.strip().startswith('Z')
def free_port():
    s=socket.socket(); s.bind(('127.0.0.1',0)); port=s.getsockname()[1]; s.close(); return port

with tempfile.TemporaryDirectory(prefix='pm-life-', dir='/tmp') as tmp:
    root=pathlib.Path(tmp).resolve(); cfg=root/'c'; cfg.mkdir(); project=root/'ws/default/demo'; project.mkdir(parents=True)
    env=dict(os.environ, PM_CONFIG_DIR=str(cfg))
    stamp='2026-01-01T00:00:00Z'
    control=free_port()
    (cfg/'config.json').write_text(json.dumps({'base_root':str(root/'ws'), 'dev':{'auto_start_docker':False,'proxy_port':0,'control_port':control}}))
    (cfg/'manifest.json').write_text(json.dumps({'version':4,'workspaces':[{'name':'default','created_at':stamp}], 'projects':[{'name':'demo','workspace':'default','repo_slug':'demo','dir':'demo','added_at':stamp,'last_accessed':stamp}]}))
    services={'front':free_port(),'storybook':free_port(),'back':free_port(),'slow':free_port(),'fail':free_port(),'orphan':free_port(),'external':free_port()}
    (cfg/'ports.json').write_text(json.dumps({'version':2,'shared':{'postgres_port':0,'redis_port':0},'ranges':{},'projects':{'default/demo':{'workspace':'default','project':'demo','path':str(project),'services':{name:{'port':port,'kind':'frontend','env':'FRONTEND_PORT'} for name,port in services.items()}}}}))
    (project/'server.py').write_text('''import os, socket, sys, time, signal
mode=sys.argv[1]
if 'PM_TEST_INVOCATION' in os.environ: open('environment-seen','w').write(os.environ['PM_TEST_INVOCATION'])
if mode=='fail': sys.exit(7)
if mode=='external':
 while True: time.sleep(.1)
if mode=='slow': time.sleep(60)
s=socket.socket(); s.setsockopt(socket.SOL_SOCKET,socket.SO_REUSEADDR,1); s.bind(('127.0.0.1',int(os.environ['FRONTEND_PORT']))); s.listen()
if mode=='orphan':
 child=os.fork()
 if child==0:
  signal.signal(signal.SIGTERM,signal.SIG_IGN)
  while True: time.sleep(.1)
 open('orphan-child','w').write(str(child))
 # Parent exits only when the test asks, after PM has captured child identities.
 while not os.path.exists('exit-parent'): time.sleep(.05)
 sys.exit(0)
while True:
 c,_=s.accept(); c.close()
''')
    def write_config():
        lines=['language: ts','config_version: local','default_services: [back, front]','services:']
        for name in services:
            # Readiness includes spawning Python and inspecting its process group.
            # The slow fixture stays pending until a newer operation cancels it.
            lines += [f'  {name}:',f'    dev_cmd: {sys.executable} server.py {name}','    port_kind: frontend','    start_timeout_secs: 15']
            if name=='external': lines += ['    external: true']
            if name in ['front','storybook','slow','fail']: lines += ['    exclusive_group: screen']
        (project/'.project.yaml').write_text('\n'.join(lines)+'\n')
    write_config()
    daemon=None; children=[]
    def command(*args): return subprocess.Popen([binary,*args],env=env,cwd=project,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    def cli(*args,ok=True):
        p=command(*args); out,err=p.communicate(timeout=30)
        assert (p.returncode==0)==ok,(args,p.returncode,out,err)
        return out+err
    def data():
        try: return json.loads((cfg/'services.json').read_text())['projects']['default/demo']
        except (FileNotFoundError,KeyError): return {}
    def start_daemon():
        p=command('__daemon'); children.append(p)
        wait(lambda: (cfg/'control.sock').exists() and p.poll() is None)
        return p
    def latest_sequence():
        try: return json.loads((cfg/'operations.json').read_text())['sequence']
        except FileNotFoundError: return 0
    try:
        daemon=start_daemon()
        cli('run','@default/demo')
        state=data(); back=state['back']['pid']; first=state['front']['pid']; port=state['front']['port']
        cli('run','front','@default/demo'); second=data()['front']['pid']
        assert second!=first and not alive(first) and alive(back)
        assert data()['front']['port']==port
        cli('run','storybook','@default/demo'); state=data()
        assert state['front']['phase']=='stopped' and state['storybook']['phase']=='running' and alive(back)
        assert not alive(second)
        print('PASS sequential replacement, exclusive group, independent API, stable port')
        batch=[command('run','front','@default/demo') for _ in range(6)]; children.extend(batch)
        for process in batch:
            out,err=process.communicate(timeout=25)
            assert process.returncode==0,(out,err)
        ledger=json.loads((cfg/'operations.json').read_text())
        assert data()['front']['generation']==ledger['service_generations']['default/demo/front']
        assert data()['front']['phase']=='running' and alive(back)
        owners=[command('proxy','start') for _ in range(3)]; children.extend(owners)
        for process in owners:
            out,err=process.communicate(timeout=10); assert process.returncode==0,(out,err)
        assert int((cfg/'daemon.pid').read_text())==daemon.pid
        print('PASS concurrent run burst and concurrent daemon ensure keep a single latest owner')


        pending=command('run','slow','@default/demo'); children.append(pending)
        wait(lambda: data().get('slow',{}).get('phase')=='starting')
        slow=data()['slow']['pid']
        cli('run','front','@default/demo')
        out,err=pending.communicate(timeout=20)
        assert pending.returncode==0 and 'superseded' in out,(out,err)
        assert not alive(slow) and data()['front']['phase']=='running'
        print('PASS latest request cancels startup')
        pending=command('run','slow','@default/demo'); children.append(pending)
        wait(lambda: data().get('slow',{}).get('phase')=='starting')
        previous=data()['slow']['pid']
        config_file=project/'.project.yaml'
        config_file.write_text(config_file.read_text().replace('exclusive_group: screen','exclusive_group: renamed'))
        cli('run','@default/demo','--service','slow','--',sys.executable,'server.py','front')
        pending.communicate(timeout=20)
        assert not alive(previous) and data()['slow']['phase']=='running'
        write_config()
        cli('stop','slow','@default/demo')
        print('PASS group rename cannot let an older request replace the latest generation')


        # A queued stop is a newer intent, so the pending start cannot revive.
        pending=command('run','slow','@default/demo'); children.append(pending)
        wait(lambda: data().get('slow',{}).get('phase')=='starting')
        cli('stop','slow','@default/demo'); pending.communicate(timeout=20)
        assert data()['slow']['phase']=='stopped'
        assert not alive(data()['slow']['pid'])
        print('PASS run/stop race')

        cli('run','fail','@default/demo',ok=False)
        assert data()['fail']['phase']=='failed'
        assert all(not alive(s['pid']) for name,s in data().items() if name in ['front','storybook','slow','fail'])
        print('PASS failed latest request does not resurrect old service')

        stranger=socket.socket(); stranger.bind(('127.0.0.1',services['front'])); stranger.listen()
        cli('run','front','@default/demo',ok=False)
        assert stranger.getsockname()[1]==services['front']; stranger.close()
        print('PASS unowned listener is not killed or reallocated')
        external=socket.socket(); external.bind(('127.0.0.1',services['external'])); external.listen()
        cli('run','external','@default/demo'); adapter=data()['external']['pid']
        cli('run','external','@default/demo'); assert not alive(adapter)
        cli('stop','external','@default/demo'); assert external.getsockname()[1]==services['external']
        external.close()
        print('PASS external adapter replacement preserves container listener')

        cli('run','orphan','@default/demo'); parent=data()['orphan']['pid']; orphan=int((project/'orphan-child').read_text())
        (project/'exit-parent').touch(); wait(lambda: not alive(parent))
        assert alive(orphan)
        cli('stop','orphan','@default/demo'); assert not alive(orphan)
        print('PASS dead leader and SIGTERM-resistant child are fully stopped')

        cli('run','front','@default/demo'); running=data()['front']['pid']
        # PID reuse must not terminate the actual process. Restore only test metadata.
        path=cfg/'services.json'; saved=path.read_text(); forged=json.loads(saved)
        forged['projects']['default/demo']['front']['start_token']='different incarnation'
        path.write_text(json.dumps(forged)); cli('stop','front','@default/demo',ok=False)
        assert alive(running); path.write_text(saved)
        print('PASS recycled PID protection')

        seq=latest_sequence(); cli('proxy','stop'); daemon.communicate(timeout=20)
        wait(lambda: not (cfg/'daemon.pid').exists())
        if (cfg/'control.sock').exists(): (cfg/'control.sock').unlink()
        daemon=start_daemon(); assert alive(running)
        cli('run','front','@default/demo'); assert latest_sequence()>seq and not alive(running)
        print('PASS daemon recovery and persistent request ordering')
        pending=command('run','slow','@default/demo'); children.append(pending)
        wait(lambda: data().get('slow',{}).get('phase')=='starting')
        interrupted=data()['slow']['pid']
        daemon.kill(); daemon.communicate(timeout=10); pending.communicate(timeout=10)
        if (cfg/'control.sock').exists(): (cfg/'control.sock').unlink()
        daemon=start_daemon()
        wait(lambda: data()['slow']['phase']=='failed')
        assert not alive(interrupted)
        cli('run','front','@default/demo')
        print('PASS crash during startup is recovered without resurrection')


        env['PM_TEST_INVOCATION']='fresh-environment'
        # Managed command overrides use the same identity; normal commands remain independent.
        cli('run','@default/demo','--service','front','--',sys.executable,'server.py','front')
        assert data()['front']['dev_cmd']=='[managed command override]'
        assert (project/'environment-seen').read_text()=='fresh-environment'
        assert 'PM_TEST_INVOCATION' not in (cfg/'operations.json').read_text()
        a=command('run','@default/demo','--',sys.executable,'-c','import time; time.sleep(.5)')
        b=command('run','@default/demo','--',sys.executable,'-c','import time; time.sleep(.5)')
        assert a.wait(timeout=10)==0 and b.wait(timeout=10)==0
        cli('run','misspelled','@default/demo',ok=False)
        cli('stop','@default/demo',ok=True)
        assert all(not alive(s['pid']) for s in data().values())
        print('PASS managed override, independent one-shot commands, stop all')
    finally:
        for state in data().values():
            pid=state.get('pid',0)
            if pid>1:
                try: os.killpg(pid,signal.SIGKILL)
                except ProcessLookupError: pass
        for p in children:
            if p.poll() is None: p.kill()
            try: p.communicate(timeout=10)
            except subprocess.TimeoutExpired: pass
