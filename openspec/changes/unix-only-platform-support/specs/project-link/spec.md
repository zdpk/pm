## REMOVED Requirements

### Requirement: `pm link` is supported only on Unix platforms

**Reason**: Subsumed by `platform-support`, which makes Unix the only platform
the system builds for. The requirement's scenario is unreachable — it presumes
PM running on a platform where PM cannot be built — and the error it specified
was raised by a stub that no longer exists.

**Migration**: None. On every platform PM supports, `pm link` behaved and
continues to behave as the capability's other requirements describe. No user of
a supported platform ever observed the removed behaviour.
