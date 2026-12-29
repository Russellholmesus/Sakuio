# Vendored frontend bundle

Built admin SPA (`admin-dist/`, embedded into the server binary) and the
default public theme (`frontend.zip`, published as a release asset),
built from the no-remote-control fork of
[sakuio-monitor/Sakuio-frontend](https://github.com/sakuio-monitor/Sakuio-frontend)
(workbench/exec pages and agent-update UI removed; install commands point
at Russellholmesus/Sakuio-agent).

The frontend source is not in this repository, so CI uses this bundle
instead of checking out the upstream frontend (which still contains the
remote-control UI). To refresh after frontend changes:

```bash
# in the frontend fork checkout
(cd apps/admin && bun x vite build)
(cd apps/public && bun x vite build)
rm -rf <this repo>/frontend-bundle/admin-dist
cp -R apps/admin/dist <this repo>/frontend-bundle/admin-dist
cp apps/public/sakuio-theme-build-*.zip <this repo>/frontend-bundle/frontend.zip
```
