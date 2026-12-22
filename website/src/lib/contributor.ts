export type Contributor = {
  handle: string;
  avatar: string;
  url: string;
};

type GitHubAccount = {
  type?: string;
  login?: string;
  avatar_url?: string;
  html_url?: string;
};

let gpuiContributors: Promise<Contributor[]> | undefined;
let zedContributors: Promise<Contributor[]> | undefined;

export function getGpuiContributors() {
  // The static build renders this list on several pages.
  return (gpuiContributors ??= loadGpuiContributors().catch((error) => {
    console.error("Failed to load GPUI contributors:", error);
    return [];
  }));
}

export function getZedContributors() {
  return (zedContributors ??= loadZedContributors().catch((error) => {
    console.error("Failed to load Zed contributors:", error);
    return [];
  }));
}

async function loadGpuiContributors(): Promise<Contributor[]> {
  const commits = await fetchGitHub<{ author: GitHubAccount | null }[]>(
    // GPUI's existing contributor history is still in the Zed repository.
    "commits",
    { path: "crates/gpui", per_page: "50" },
  );

  return collectContributors(commits.map(({ author }) => author));
}

async function loadZedContributors(): Promise<Contributor[]> {
  const accounts = await fetchGitHub<GitHubAccount[]>("contributors", {
    per_page: "50",
  });

  return collectContributors(accounts);
}

async function fetchGitHub<T>(
  endpoint: "commits" | "contributors",
  params: Record<string, string>,
): Promise<T> {
  const url = new URL(
    `https://api.github.com/repos/zed-industries/zed/${endpoint}`,
  );
  url.search = new URLSearchParams(params).toString();
  const headers = new Headers({ Accept: "application/vnd.github+json" });
  const token = import.meta.env.GITHUB_PERSONAL_ACCESS_TOKEN;
  if (token) headers.set("Authorization", `Bearer ${token}`);

  const response = await fetch(url, { headers });
  if (!response.ok) {
    throw new Error(
      `GitHub ${endpoint} request failed (HTTP ${response.status})`,
    );
  }
  return response.json();
}

function collectContributors(
  accounts: (GitHubAccount | null)[],
): Contributor[] {
  const authors = new Map<string, Contributor>();
  for (const account of accounts) {
    if (account?.type !== "User") continue;
    const { login, avatar_url, html_url } = account;
    if (!login || !avatar_url || !html_url || authors.has(login)) continue;
    const avatar = new URL(avatar_url);
    avatar.searchParams.set("s", "64");
    authors.set(login, {
      handle: login,
      avatar: avatar.href,
      url: html_url,
    });
  }
  return [...authors.values()];
}
