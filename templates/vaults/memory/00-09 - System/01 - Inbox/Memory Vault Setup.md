# Memory vault setup

Follow this only once, then delete this note. `Memory` is the first vault to create: the company vaults depend on it.

## 1. Copy the template

- [ ] From the root of `knowledge-kit`, copy `templates/vaults/memory` into the folder that will hold all the vaults, under the exact name `Memory`, with the capital letter: the skills and the other vaults look for it under that name.

Linux or macOS:

```bash
root="$HOME/knowledge"
mkdir -p "$root"
if [ -e "$root/Memory" ]; then
  echo "Memory already exists: nothing was copied."
else
  cp -r templates/vaults/memory "$root/Memory"
fi
```

Windows (PowerShell):

```powershell
$root = "C:\path\to\knowledge"
New-Item -ItemType Directory -Force $root | Out-Null
if (Test-Path "$root\Memory") {
  "Memory already exists: nothing was copied."
} else {
  Copy-Item -Recurse -Force templates\vaults\memory "$root\Memory"
}
```

## 2. Open it in Obsidian

- [ ] "Open folder as vault", then install and enable the Templater (note templates) and Excalidraw (diagram) plugins. The Templater settings are already in the vault.
- [ ] Insert `Template Session` into an empty note: the date and time must appear.
- [ ] Open [[Knowledge Architecture]]: the diagram must appear.
- [ ] Bookmark `01 - Inbox`.

## 3. Fill in what agents read

- [ ] [[Communication Preferences]] and [[Development Preferences]]: replace each "To be specified".
- [ ] [[Agent Rules]] and [[Working Methods]]: read them through, then remove what does not suit you.
- [ ] Keep it short: these notes are loaded in every session.

## 4. Connect Claude Code

- [ ] In `~/.claude/CLAUDE.md`, with the real path:

```markdown
Vault root on this machine: /path/to/knowledge

@/path/to/knowledge/Memory/80-89\ -\ AI/81\ -\ Agent\ Brief/Agent\ Rules.md
@/path/to/knowledge/Memory/80-89\ -\ AI/81\ -\ Agent\ Brief/Communication\ Preferences.md
@/path/to/knowledge/Memory/80-89\ -\ AI/81\ -\ Agent\ Brief/Development\ Preferences.md
@/path/to/knowledge/Memory/80-89\ -\ AI/81\ -\ Agent\ Brief/Working\ Methods.md
```

- [ ] In `~/.claude/settings.json`, add the vaults folder to `permissions.additionalDirectories`.
- [ ] Install the `knowledge` plugin from the `knowledge-kit` repository, which contains the `memory-*` skills.

## 5. Sync

- [ ] Syncthing: share the folder with the ID `obsidian-memory` and enable file versioning.
- [ ] On a Linux machine that receives the vault from Windows, enable "Ignore Permissions".
- [ ] `.stignore` is not synced: copy it to each machine.

## 6. Finish

- [ ] Regenerate `Tree Structure` with `Template Tree Structure`.
- [ ] Create a company: follow `Company Vault Setup`, in the Inbox of `templates/vaults/company`.
