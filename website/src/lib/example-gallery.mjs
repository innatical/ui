export const examplesDirectory =
  "https://github.com/zed-industries/gpui/tree/main/crates/gpui/examples";
const sourceDirectory =
  "https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples";
const nestedSources = {
  image: "image/image.rs",
  svg: "svg/svg.rs",
  view_example: "view_example/view_example_main.rs",
};

function galleryProperties(node, properties) {
  node.data ??= {};
  node.data.hProperties = { ...node.data.hProperties, ...properties };
}

export function formatExampleGallery(tree) {
  const start = tree.children.findIndex(
    (node) =>
      node.type === "heading" &&
      node.data?.hProperties?.id === "framework-examples",
  );
  if (start < 0) return;

  for (const [index, node] of tree.children.entries()) {
    if (index <= start) continue;
    if (node.type === "heading" && node.depth <= 2) break;
    const heading = tree.children[index - 1];
    if (
      node.type !== "list" ||
      heading.type !== "heading" ||
      heading.depth !== 3
    )
      continue;

    galleryProperties(node, {
      "data-example-group": "",
      className: ["not-prose", "grid", "gap-3", "sm:grid-cols-2"],
    });

    for (const item of node.children) {
      const [paragraph] = item.children;
      if (paragraph?.type !== "paragraph") continue;
      const [name, description] = paragraph.children;
      if (name?.type !== "inlineCode" || !/^[a-z][a-z_0-9]*$/.test(name.value))
        continue;

      galleryProperties(item, {
        "data-example": name.value,
        className: [
          "min-w-0",
          "rounded",
          "border",
          "bg-white",
          "p-3",
          "text-sm",
        ],
      });
      if (description?.type === "text")
        description.value = description.value.replace(/^:\s*/, "");
      paragraph.children[0] = {
        type: "link",
        url: `${sourceDirectory}/${nestedSources[name.value] ?? `${name.value}.rs`}`,
        children: [name],
        data: {
          hProperties: {
            className: ["mb-1", "block", "wrap-anywhere"],
          },
        },
      };
    }
  }
}
