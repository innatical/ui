function containsLink(node) {
  return node.tagName === "a" || node.children?.some(containsLink);
}

export function rehypeHeadingPermalinks() {
  return (tree) => {
    const nodes = [...tree.children];
    while (nodes.length) {
      const node = nodes.pop();
      if (node.type !== "element") continue;

      const { id } = node.properties;
      if (/^h[1-6]$/.test(node.tagName) && typeof id === "string" && id) {
        // Wrapping an authored link would produce invalid nested anchors.
        if (node.children.some(containsLink)) continue;
        node.children = [
          {
            type: "element",
            tagName: "a",
            properties: {
              href: `#${encodeURIComponent(id)}`,
              className: ["heading-permalink"],
            },
            children: node.children,
          },
        ];
      } else {
        for (const child of node.children) nodes.push(child);
      }
    }
  };
}
