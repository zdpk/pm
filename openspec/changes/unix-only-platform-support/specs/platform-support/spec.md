## ADDED Requirements

### Requirement: Unix is the only supported platform

The system SHALL support Unix platforms only — macOS and Linux — and SHALL fail
to build on any other platform with a single diagnostic naming the supported
set.

The system SHALL NOT carry per-function fallbacks for unsupported platforms. A
stub that returns an error or a fixed value does not constitute support: it
defers the failure to run time, spreads one decision across every call site, and
in the case of a liveness probe returning a fixed value it reports facts that
are not true. The build SHALL refuse instead.

Because the platform is decided for the whole tool, no individual command,
capability, or requirement SHALL restate it as a per-feature limitation.

#### Scenario: an unsupported platform fails at build time

- **WHEN** the system is compiled for a non-Unix target
- **THEN** compilation fails with one diagnostic naming macOS and Linux as the supported platforms
- **AND** no binary is produced

#### Scenario: no runtime platform fallbacks remain

- **WHEN** the source is inspected for platform-conditional items
- **THEN** the only non-Unix branch is the build-time failure
- **AND** no function returns an error or a fixed value on the grounds of the platform

#### Scenario: supported behaviour is unchanged

- **GIVEN** a build for macOS or Linux
- **WHEN** the platform-conditional guards are removed
- **THEN** every command behaves exactly as before, because each guard selected the branch that platform already took
