# Create your first plugin

Plugins add features to Tisty: pages, commands, blocks for documents and connections to other services. Each one uses only the permissions the person accepts.

This guide starts from a template that shows your open tasks. By the end, you will have the plugin installed in Tisty and changed by you.

**Requirements**

- Node.js 22.18 or later
- Git
- Tisty 1.61 or later. Until it is the stable version, download a test version from [GitHub](https://github.com/rgment-dev/Tisty/releases).
- Edge or Chrome, to run the tests
- Basic knowledge of TypeScript

## Step 1: Create the project

Run these commands in the folder of your projects:

```sh
git clone --depth 1 --filter=blob:none --sparse https://github.com/rgment-dev/Tisty tisty-creator
git -C tisty-creator sparse-checkout set npm/create-plugin
node tisty-creator/npm/create-plugin/create.mjs my-plugin
```

The first two download the plugin creator to the folder `tisty-creator`. The third one runs it: it asks for the name to show, the author and your GitHub username, and creates the project in `my-plugin`. The name of that folder is the id of the plugin.

## Step 2: Build the plugin

```sh
cd my-plugin
git init -b main
npm install
npm run build
```

The built version is left in `my-plugin/package`. That is the folder you install in Tisty.

## Step 3: Install it in Tisty

1. Open **Settings › Plugins**.
2. Turn on **Allow community plugins**.
3. Select **Install it from its folder** and choose the folder `package`.
4. Review the permissions. Tick the optional ones too, because this guide uses them.
5. Confirm the installation.

The plugin adds two things:

- **Open tasks**, a page in the sidebar.
- **Add a task to review the open ones**, a command in the action palette (`Ctrl`/`⌘` + `Shift` + `P`).

![The plugin's “Open tasks” page, with three tasks, one of them overdue](../../../assets/screens/plugins/en-open-tasks.png)

## Step 4: Change the plugin

The page shows the total of open tasks. This change adds how many are overdue: “3 open tasks · 1 overdue”.

The texts are in `src/words/`, with one file for each language. In each file, add the text `late` below `count`:

```ts
// src/words/en.ts
late: (tasks: number) => `${tasks} overdue`,

// src/words/es.ts
late: (tasks) => (tasks === 1 ? "1 vencida" : `${tasks} vencidas`),

// src/words/fr.ts
late: (tasks) => `${tasks} en retard`,
```

The list is drawn in `src/ui/task-list.ts`. Replace the line that starts with `say(summary` with this code:

```ts
const today = dayOf(new Date());
const late = tasks?.filter((task) => isOverdue(task, today)).length ?? 0;
const total = tasks?.length ? words.count(tasks.length) : words.none;
say(summary, loading ? words.loading : late ? `${total} · ${words.late(late)}` : total);
```

## Step 5: Add a test

The tests open the plugin in a browser, with a simulated Tisty. Add this one at the end of `tests/e2e/review.test.ts`:

```ts
test("the list says how many tasks are overdue", async (t) => {
  const tasks = [task("Pay the rent", { deadline: "2020-01-31" }), task("Call home")];
  const mine = await tisty(t, { language: "en", answers: { "tasks.list": { items: tasks, next: null } } });
  const view = await mine.open("view.html");
  await view.getByText("2 open tasks · 1 overdue").waitFor();
});
```

## Step 6: Check the plugin

```sh
npm run check
```

This command builds the plugin, runs the tests and checks the permissions and the isolation. If it finds a problem, it says which one. If all is well, it ends with `ok all that was checked passes`.

To see the change in Tisty, remove the plugin in **Settings › Plugins** and install the folder `package` again. The page **Open tasks** says how many are overdue, if there are any. Removing it deletes its data, but not your tasks or your documents.

## Common errors

| Message | Solution |
| :-- | :-- |
| `cannot be the id of a plugin` | Use between 3 and 40 lowercase letters, numbers or dashes. The name starts with a letter. |
| `no Chromium, Edge or Chrome opens here` | Run `npx playwright-core install chromium`. |
| The option to install does not appear | Update Tisty and turn on **Allow community plugins**. |
