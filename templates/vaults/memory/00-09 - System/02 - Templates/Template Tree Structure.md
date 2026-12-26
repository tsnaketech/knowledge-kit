<%*

function buildAsciiTree(folder, prefix = "") {
  let out = "";
  const children = [...folder.children]
    .filter(c => !c.name.startsWith("."))
    .sort((a, b) => {
      const aIsFolder = Boolean(a.children);
      const bIsFolder = Boolean(b.children);
      if (aIsFolder !== bIsFolder) return aIsFolder ? -1 : 1;
      return a.name.localeCompare(b.name);
    });

  children.forEach((child, index) => {
    const isLast = index === children.length - 1;
    const connector = isLast ? "└── " : "├── ";
    const nextPrefix = prefix + (isLast ? "    " : "│   ");

    if (child.children) {
      out += `${prefix}${connector}${child.name}/\n`;
      out += buildAsciiTree(child, nextPrefix);
    } else {
      out += `${prefix}${connector}${child.name}\n`;
    }
  });
  return out;
}

tR += "```text\n" + buildAsciiTree(app.vault.getRoot()) + "```";
_%>