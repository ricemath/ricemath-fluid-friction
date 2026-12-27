Plan: move gate job to shared image (digest), trim gate-setup.sh to fetch only, update gate-prerequisites.mjs cases, keep tools/gate.sh unchanged.
13:18 wrote ci.yml, gate-setup.sh; removed gate-setup-covers-gate.mjs (only checks tool installs). Next: gate-prerequisites.mjs cases.
13:19 gate-prerequisites 73/73 pass. Committing.
13:19 committed 6b88696c. gate.sh not run here (tools absent). Done.
