# Rules for plugins

These rules apply to the plugins published in Tisty's directory. A plugin that does not meet them is not published. If it is already published, it is withdrawn.

## Requirements

| Requirement | What is asked |
| :-- | :-- |
| **Public code** | The code is in a public repository on GitHub. Tisty builds the plugin from that code. |
| **Licence** | The plugin uses one of the accepted licences. If it includes code or assets made by others, their licences allow it. |
| **Complete description** | It explains what the plugin does. If it sends data, it says which data, to which site and what for. |
| **Justified permissions** | The plugin asks only for the permissions it uses and gives the reason for each one. |
| **Tests** | They cover at least 80 % of the code and pass on Windows and macOS. |
| **Changelog** | Each new version describes its changes in `CHANGELOG.md`. |
| **Size** | The compressed package weighs 2 MB at most. |

## What is not allowed

- Hiding or obfuscating code, or downloading it at run time.
- Evading the permissions, the isolation or the review.
- Sending data to sites that are not in the manifest.
- Using a person's data for a purpose other than the declared one.
- Presenting the plugin as official or endorsed by Tisty.
- Copying the name, the icon or the description of another plugin.
- Showing advertising.

## What is allowed with conditions

| Case | Condition |
| :-- | :-- |
| **Internet connection** | The manifest names each site, and the person decides whether to authorize it. |
| **Third-party libraries** | The manifest states their exact version and their licence. |
| **Code from another plugin** | Its licence allows it, and the README says which plugin it comes from. |
| **Paid services** | The description says so. |
| **Usage measurement** | It comes turned off, and only the person can turn it on. |
| **Code written with AI** | It meets the same rules, and the author answers for it. |

## Review

Every version goes through an automatic review. In these cases a moderator also takes part:

| Version | What the moderator does |
| :-- | :-- |
| The first of each plugin | Authorizes the start of the review |
| The first, if it asks for a [risky or critical](permissions.md#risk-levels) permission | Approves it before it is published |
| A new one that asks for a critical permission | Approves it before it is published |
| A new one that asks for more permissions or a wider scope | Approves it before it is published |
| One that comes from another repository or another account | Authorizes the review and approves it |
| The first one, if whoever opens the pull request does not own the repository | Approves it before it is published |
| A new one, if whoever opens the pull request neither owns the repository nor proposed the previous version | Authorizes the review and approves it |
| One stopped by the automatic review | Decides whether it is reviewed again or approves it |

The rest are published automatically once they pass the review.

## Responsibility

The author answers for the plugin and for the data it handles. Passing the review does not mean that Tisty endorses or guarantees the plugin.

## Withdrawing a plugin

- **At the author's request:** it is withdrawn within 7 days.
- **After a report:** Tisty tells the author, who has 7 days to answer. If someone is at risk, it is withdrawn at once.
- **For security or for not meeting the rules:** it is withdrawn from the directory, and each computer that has the plugin pauses it the next time it updates the directory. Each person decides whether to turn it on again.

## Sharing a plugin outside the directory

You can also share your plugin as a folder or as a `.zip` file. These rules do not apply in that case, and Tisty warns whoever installs it that the plugin is not verified.
