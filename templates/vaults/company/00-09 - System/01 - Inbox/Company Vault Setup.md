# Company vault setup

Follow this once per company, then delete this note. The `Memory` vault must already exist: create it from `templates/vaults/memory`.

## 1. Copy the template

- [ ] From the root of `knowledge-kit`, copy `templates/vaults/company` next to `Memory`, under the company's name. The vaults must stay side by side: `AGENTS.md` points to `../Memory`.
- [ ] Replace `COMPANY_NAME` with the real name. The commands below do both: adapt the first two lines.

Linux or macOS:

```bash
root="$HOME/knowledge"
name="MyCompany"
if [ -e "$root/$name" ]; then
  echo "$name already exists: nothing was copied."
else
  cp -r templates/vaults/company "$root/$name"
  for f in "AGENTS.md" "00-09 - System/00 - Overview/Index.md" "80-89 - AI/81 - Agent Brief/Company Context.md"; do
    sed -i.bak "s/COMPANY_NAME/$name/g" "$root/$name/$f" && rm "$root/$name/$f.bak"
  done
fi
```

Windows (PowerShell):

```powershell
$root = "C:\path\to\knowledge"
$name = "MyCompany"
$target = Join-Path $root $name
if (Test-Path $target) {
  "$name already exists: nothing was copied."
} else {
  Copy-Item -Recurse -Force templates\vaults\company $target
  $utf8 = New-Object System.Text.UTF8Encoding($false)
  Get-ChildItem $target -Recurse -Filter *.md | Where-Object { $_.Name -in "AGENTS.md","Index.md","Company Context.md" } | ForEach-Object {
    $t = [IO.File]::ReadAllText($_.FullName, $utf8).Replace("COMPANY_NAME", $name)
    [IO.File]::WriteAllText($_.FullName, $t, $utf8)
  }
}
```

## 2. Open it in Obsidian

- [ ] "Open folder as vault", then install and enable the Templater plugin: the note templates need it. Its settings are already in the vault.
- [ ] Insert `Template Session` into an empty note: the date and time must appear.
- [ ] Bookmark `01 - Inbox`.

## 3. Adapt it to the company

- [ ] Fill in [[Company Context]].
- [ ] Add the company's own prohibitions to [[Agent Rules]] and `AGENTS.md` (for example, no penetration test material for a company that performs them).
- [ ] Do not delete unused categories: an empty category does no harm, and the numbers stay the same in every vault.

## 4. Connect the rest

- [ ] Syncthing: share the new folder with its own ID, for example `obsidian-mycompany`, and enable file versioning. On a Linux machine that receives the vault from Windows, enable "Ignore Permissions". `.stignore` is not synced: copy it to each machine.
- [ ] Add the vault to `Memory` (Index, `Knowledge Architecture`) and to the boundary section of the other companies.
- [ ] `memory-*` skills: nothing to adapt, they detect the vault on their own. Check by asking the agent to load a project of this company.
- [ ] Regenerate `Tree Structure` with `Template Tree Structure`.
