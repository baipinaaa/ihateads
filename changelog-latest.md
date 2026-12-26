## [1.0.165]

- **Fork sync**: brings in upstream changes from v1.0.140 through v1.0.164, including Trusted Wi-Fi saved-access-point pausing, security hardening (tap-only picker/installer/menu actions, per-start userscript paths, WebUI Content-Security-Policy, separate icon key), faster WebUI and DNS, lower memory use, and the latest release fixes.
- **Fork update channel**: module metadata, `update.json`, README/docs, `module.yaml`, release checks and in-app repository links point to `baipinaaa/ihateads`; releases use the fork's GitHub Actions signing setup.
- **Transparent app icon edges (fork fix kept)**: `.app-ico` and `.top-app-ico` in `module/webroot/style.css` keep a transparent background so launcher and notification icons do not show a dark square or grey border. The CSS cache-buster in `module/webroot/index.html` moves to `v=1165`.
