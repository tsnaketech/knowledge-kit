# Vault templates

[Français](README.fr.md)

Empty Obsidian vaults, ready to copy. They match the structure that the `memory-*` skills expect.

| Template | Copy it as | Holds |
|---|---|---|
| [`memory`](memory) | `Memory` (exact name) | What applies everywhere: preferences, rules, global decisions and lessons |
| [`company`](company) | The company's name, once per company | Everything about one company: strategy, product, engineering, projects, sessions |

Create `Memory` first, because company vaults point to it. All vaults must sit side by side in the same folder:

```
knowledge/
├── Memory/
└── <Company>/
```

Each template has a setup checklist in `00-09 - System/01 - Inbox`. Follow it, then delete it.

## Good to know

- **Language.** Folder names and notes are in English. You can translate the notes: the skills write in the language the vault already uses. Keep the folder names, file names, properties and `status` values as they are.
- **Plugins.** None are bundled. Both vaults need [Templater](https://github.com/SilentVoid13/Templater), and `memory` also uses [Excalidraw](https://github.com/zsviczian/obsidian-excalidraw-plugin) for its diagram.
- **`.gitkeep` files.** They only keep empty folders in Git. Obsidian does not show them.
