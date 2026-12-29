## [1.0.180]

- **Fork sync**: brings in upstream changes from v1.0.166 through v1.0.179, including Website controls (Filters), optional Data usage counters and app limits, Protection profiles with scheduling, reusable DNS exceptions/local overrides/encrypted DNS provider selection and block preview, Certificates installation guidance, DNS provider icons, and the latest security and CI fixes.
- **Fork update channel**: module metadata, `update.json`, README/docs, `module.yaml`, release checks and in-app repository links point to `baipinaaa/ihateads`; releases use the fork's GitHub Actions signing setup.
- **Transparent app icon edges (fork fix kept)**: `.app-ico` and `.top-app-ico` in `module/webroot/style.css` keep a transparent background so launcher and notification icons do not show a dark square or grey border. The CSS cache-buster in `module/webroot/index.html` moves to `v=1178`.
