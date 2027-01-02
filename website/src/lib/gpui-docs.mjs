import { readFileSync, realpathSync } from "node:fs";
import { dirname, isAbsolute, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { formatExampleGallery } from "./example-gallery.mjs";

export const chaptersDirectory = new URL("../../../docs/src/", import.meta.url);
export const examplesRoot = fileURLToPath(
  new URL("../../../crates/gpui/examples/", import.meta.url),
);
const chaptersRoot = fileURLToPath(chaptersDirectory);
const communityPage = fileURLToPath(
  new URL("../markdown/community.md", import.meta.url),
);

const rustIncludePattern =
  /^([ \t]*)\{\{#include ([^\s:]+\.rs):(\d+):(\d+)\}\}[ \t]*$/gm;

export const introductionChapter = { id: "quick-start", title: "Introduction" };

export function chapterId(path) {
  return path.replace(/\.md$/, "");
}

export function chapterSegment(id) {
  return id === introductionChapter.id || id === "introduction"
    ? undefined
    : id;
}

export function chapterHref(id) {
  const segment = chapterSegment(id);
  return segment ? `/docs/${segment}/` : "/docs/";
}

export function parseSummary(markdown) {
  const groups = [{ title: "", chapters: [] }];
  for (const line of markdown.split(/\r?\n/)) {
    const group = /^# (.+)$/.exec(line);
    if (group && group[1] !== "Summary") {
      groups.push({ title: group[1], chapters: [] });
    }

    const chapter = /^(?:- )?\[([^\]]+)\]\(\.\/([^)]+\.md)\)$/.exec(line);
    if (chapter) {
      groups.at(-1).chapters.push({
        title: chapter[1],
        id: chapterId(chapter[2]),
      });
    }
  }
  return groups.filter((group) => group.chapters.length > 0);
}

function inside(root, path) {
  const difference = relative(root, path);
  return (
    difference !== ".." &&
    !difference.startsWith(`..${sep}`) &&
    !isAbsolute(difference)
  );
}

function resolveExamplePath(chapter, path) {
  const target = resolve(dirname(chapter), path);
  if (
    isAbsolute(path) ||
    !inside(examplesRoot, target) ||
    !inside(examplesRoot, realpathSync(target))
  ) {
    throw new Error(`GPUI snippet is outside the examples directory: ${path}`);
  }
  return target;
}

// Translate only the mdBook conventions used by the imported chapters.
export function remarkGpuiDocs() {
  return (tree, file) => {
    if (
      !file.path ||
      (!inside(chaptersRoot, file.path) && file.path !== communityPage)
    )
      return;

    if (file.path === resolve(chaptersRoot, `${introductionChapter.id}.md`)) {
      const heading = tree.children.find(
        (node) => node.type === "heading" && node.depth === 1,
      );
      if (heading) {
        heading.children = [{ type: "text", value: introductionChapter.title }];
      }
    }

    const pending = [tree];
    while (pending.length > 0) {
      const node = pending.pop();
      if (node.type === "heading") {
        const last = node.children.at(-1);
        const anchor =
          last?.type === "text" && /\s+\{#([\w-]+)\}$/.exec(last.value);
        if (anchor) {
          last.value = last.value.slice(0, anchor.index);
          node.data ??= {};
          node.data.hProperties = { ...node.data.hProperties, id: anchor[1] };
        }
      } else if (node.type === "link" || node.type === "definition") {
        const link = /^((?!\/|[\w+.-]+:)[^#]+\.md)(#.*)?$/.exec(node.url);
        if (link) {
          const target = resolve(dirname(file.path), link[1]);
          if (inside(chaptersRoot, target)) {
            const id = chapterId(
              relative(chaptersRoot, target).split(sep).join("/"),
            );
            node.url = `${chapterHref(id)}${link[2] ?? ""}`;
          }
        }
      } else if (node.type === "code") {
        node.value = node.value.replace(
          rustIncludePattern,
          (_, indent, path, first, last) => {
            const target = resolveExamplePath(file.path, path);
            const lines = readFileSync(target, "utf8").split(/\r?\n/);
            const start = Number(first);
            const end = Number(last);
            if (start < 1 || end < start || end > lines.length) {
              throw new Error(
                `Invalid GPUI snippet range: ${path}:${first}:${last}`,
              );
            }
            return lines
              .slice(start - 1, end)
              .map((line) => (line ? `${indent}${line}` : ""))
              .join("\n");
          },
        );
      }
      if (node.children) pending.push(...node.children);
    }

    if (file.path === resolve(chaptersRoot, "examples.md")) {
      formatExampleGallery(tree);
    }
  };
}
