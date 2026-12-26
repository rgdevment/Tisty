# Open tasks

A plugin for [Tisty](https://www.tisty.app/) that shows the open tasks waiting
for you and for your agents, and can create a task to review them.

It reads your tasks and creates that one only when you ask for it. It sends
nothing out and includes no libraries.

## Develop

Requires [Node.js](https://nodejs.org) 22.18 or later, and Edge or Chrome for the
tests.

```sh
npm install
npm run build    # builds the plugin in package/
npm run check    # runs the tests and every check of the directory
npm run update   # brings the latest sdk/
```

To see it in Tisty 1.61 or later, open **Settings › Plugins**, turn on **Allow
community plugins**, press **Install it from its folder** and choose `package/`.

## Learn more

- [Create your first plugin](https://github.com/rgment-dev/Tisty/blob/main/docs/plugins/en/first-plugin.md)
- [What a plugin can add](https://github.com/rgment-dev/Tisty/blob/main/docs/plugins/en/what-it-can-add.md)
- [API reference](https://github.com/rgment-dev/Tisty/blob/main/docs/plugins/en/api.md)
- [Publish it](https://github.com/rgment-dev/Tisty/blob/main/docs/plugins/en/prepare.md)

## Licence

[MIT](LICENSE), `sdk/` included.
