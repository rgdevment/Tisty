# Plugins

A plugin adds a feature to Tisty, such as the diary or the Brainsty map.
Tisty comes with five, already on. You don't have to do anything to use them.
If one is no use to you, turn it off or remove it. Your tasks and documents stay as they are.

## The five Tisty comes with

| Plugin | What it is for | More |
| :-- | :-- | :-- |
| **Diary** | Writing what happened each day, with short notes stuck to it | [Diary](Documents#diary) |
| **Ideas** | Keeping loose ideas on one sheet, until one becomes a task or goes into a document | [Ideas](Documents#ideas) |
| **Brainsty** | Seeing on a map how your tasks and documents link to each other | [The Brainsty network](Brainsty-Network) |
| **Diagrams** | Drawing the diagrams in your documents and editing them in their window | [Diagrams](Diagrams) |
| **Agents** | Arranging the rules, skills and hooks of your AI assistants | [Agents](AGENTS-Folder) |

Your tasks, your documents, sync and your agent's connection are not plugins: they are always there.

## Turn on, turn off or remove

In **Settings › Plugins**, the **Installed** list has a row for each one, with its switch. Beside it you see how many you use, for example **On: 4 of 5**.

- **Turn it off**: use its switch. It counts at once, only on this computer, and it stays off even if you close Tisty or update it.
- **Turn it on**: use the same switch. It comes back as you left it, with no restart.
- **Remove it**: open the **«…»** menu of its row and choose **Remove**. Its files, its permissions and what it saved are deleted. It does not come back by itself when you update Tisty.
- **Install it again**: below the list, at **By Tisty, not installed**, press **Install** beside its name. It needs no internet. Tisty shows you what it needs and, apart, what is optional, unmarked: mark what you want to give it and press **Install**.

The blue **Official** mark beside a name says Tisty made it.

## Install other plugins

**Explore plugins**, in **Settings › Plugins**, opens Tisty's directory.

1. Press **Update the directory** to bring the list. It is downloaded only when you press that button.
2. Search by name, keyword or author, and open one to see what it does and what it asks for.
3. Press **Install**, look over its permissions and confirm.

The directory shows only Tisty's own until you turn on **Allow community plugins**, in **Settings › Plugins**. It is off by default.

Community plugins are made by other people. The ones in the directory passed an automatic review and are signed, so nobody can change them on the way. They can still have faults: install one only if you trust its author. If you turn that switch off, community plugins stop and do not open until you turn it on.

With the switch on you can also install one that is not in the directory, with **Install from a file…**. Tisty did not review it.

Do you want to make one? Start with the [developer guide](https://github.com/rgment-dev/Tisty/blob/main/docs/plugins/en/index.md).

## What happens to your things when you turn one off or remove it

Your tasks and documents stay as they are. This is what changes:

- **Your diary and your ideas** stay in your Library. They open and are edited like any Markdown document, and the quick capture no longer offers that mode.
- **Your diagrams** show as a code block inside the document. When you turn **Diagrams** on, the drawing comes back.
- **The links** between your tasks and documents go on working. Without **Brainsty** only the map is gone.
- **Your rules, skills and hooks** stay in their folder and open like any document, without their card or the sync buttons. Tisty stops writing in your assistants' files, which stay as they were. Your assistants' connection to Tisty does not change. Nor can they propose changes in that folder; what they had already proposed you can approve or discard.

Removing it also loses what the plugin kept apart, such as what you wrote in the **Diary** and have not sent yet.

> [!NOTE]
> Turning **Agents** off or removing it does not take out your hooks: your assistants go on running them. To stop one, first use [**Take it out of the agents**](Hooks-and-Skills#register) on its page.
>
> When you turn **Agents** on again, Tisty goes back to writing where it left off. If you changed a file by hand in the meantime, it does not replace it without asking you.

## Permissions

A permission says what a plugin can do, such as reading your documents or making a task. Tisty checks it every time.

Tisty's five come with all their permissions already given. If you remove one and install it again, you choose the optional ones anew.
None of the five asks to connect to the internet.

**To see them or take them back**

1. In **Settings › Plugins**, open the **«…»** menu of its row and choose **Configure**.
2. Under **Permissions given** is each one, with its reason and a switch.
3. Turn off the one you want to take back. It counts from that moment.

- The ones marked **Needed** it cannot work without. If you take one back, the plugin is **Paused** until you give it back in that same window, under **It needs**.
- The others are optional: without them it works all the same, with a little less. The ones you have not given are under **You can also give it**.

**If a new version asks for new permissions**

Its row says **Paused** and the plugin does not open until you answer, even if what is new is optional.
Meanwhile, Tisty does the same without it.
Press **See what it asks for**, in that row: you see what is new first and, below, the permissions it already has. Mark the optional ones you want to give it and press **Update**.
If the new version only stops asking for something, Tisty does not ask you.

## If one stops

If a plugin stops answering, Tisty turns it off and goes on working without it.

- Its row says **Stopped** · «It stopped answering and Tisty turned it off.».
- If you had it in front of you, a notice at the bottom right tells you, for example **Brainsty closed**.
- To open it again, use its switch, or **Turn on again** in that notice.

On a Mac, one that gets stuck can hold up Tisty's window too. If it does, close Tisty and open it again.

What was already saved does not change. If you had something unsaved in a diagram's window, the window offers **Copy**, and Tisty's main window keeps another copy until you close it. Only the name you were typing at that moment is lost.

If Tisty cannot start while it loads one, it starts without it. Its row says **Failed**, and you turn it on with its switch.

## Not the Tisty plugin for your agent

The **Tisty plugin** for Claude Code is something else: you install it in your agent, not in Tisty, and it connects the two. [With a plugin](Agents-and-MCP#with-a-plugin) covers it.
