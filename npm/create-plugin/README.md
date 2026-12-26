# create-tisty-plugin

Creates a plugin for [Tisty](https://www.tisty.app/) from a template that builds
and passes every check.

```sh
npm create tisty-plugin my-plugin
```

It asks for the name of the plugin, the author and your GitHub user. It writes
that folder and nothing else.

If npm does not find it, it is not published yet: the first step of the
[guide](https://github.com/rgment-dev/Tisty/blob/main/docs/plugins/en/first-plugin.md)
runs it from Tisty's repository, and then builds, installs and changes the plugin.

Requires Node.js 22.18 or later. [MIT](LICENSE).
