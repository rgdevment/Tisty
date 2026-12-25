# create-tisty-plugin

Starts a plugin for [Tisty](https://www.tisty.app/): one that builds, passes its
check and is yours to change.

```sh
npm create tisty-plugin my-plugin
```

The name of the folder is the id of the plugin. It asks for its name, who makes
it and your user on GitHub, or takes them from the line:

```sh
npm create tisty-plugin my-plugin -- --name "My plugin" --author "Ana" --github ana
```

The command and the example it starts from by default are MIT alone.

It writes that folder and nothing else: it installs nothing and sends nothing
out. Inside, `npm run update` brings the last `sdk/` Tisty published, whenever
you want it.
