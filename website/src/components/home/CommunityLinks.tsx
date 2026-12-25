import CompactLink from "@/components/CompactLink";
import { communityChannels, contributingGuideHref } from "@/lib/community";

const { discord, discussions } = communityChannels;

const links = [
  {
    href: discord.href,
    label: "Join Discord",
    viewBox: "0 0 64 48",
    icon: (
      <path d="M40.575 0C39.956 1.099 39.401 2.235 38.895 3.397a49.3 49.3 0 0 0-14.497 0A34 34 0 0 0 22.719 0 50.5 50.5 0 0 0 9.648 4.028C1.39 16.265-.846 28.186.266 39.943a52 52 0 0 0 16.025 8.044 38.7 38.7 0 0 0 3.435-5.531 29 29 0 0 1-5.405-2.576c.455-.328.897-.669 1.326-.998a36.96 36.96 0 0 0 32.038 0c.429.354.871.695 1.326.998a32 32 0 0 1-5.418 2.589 38.6 38.6 0 0 0 3.435 5.531 52 52 0 0 0 16.025-8.032c1.314-13.638-2.248-25.458-9.408-35.927A50.3 50.3 0 0 0 40.575 0ZM21.14 32.707c-3.119 0-5.708-2.829-5.708-6.327 0-3.498 2.488-6.339 5.695-6.339 3.208 0 5.759 2.854 5.708 6.339-.05 3.486-2.513 6.327-5.695 6.327Zm21.039 0c-3.132 0-5.695-2.829-5.695-6.327 0-3.498 2.487-6.339 5.695-6.339 3.207 0 5.746 2.854 5.695 6.339-.05 3.486-2.513 6.327-5.695 6.327Z" />
    ),
  },
  {
    href: discussions.href,
    label: discussions.title,
    icon: (
      <g
        fill="none"
        stroke="currentColor"
        strokeWidth="2"
        strokeLinecap="round"
        strokeLinejoin="round"
      >
        <path d="M15 22v-4a4.8 4.8 0 0 0-1-3.5c3 0 6-2 6-5.5.08-1.25-.27-2.48-1-3.5.28-1.15.28-2.35 0-3.5 0 0-1 0-3 1.5-2.64-.5-5.36-.5-8 0C6 2 5 2 5 2c-.3 1.15-.3 2.35 0 3.5A5.4 5.4 0 0 0 4 9c0 3.5 3 5.5 6 5.5-.39.49-.68 1.05-.85 1.65S8.93 17.38 9 18v4" />
        <path d="M9 18c-4.51 2-5-2-7-2" />
      </g>
    ),
  },
  {
    href: contributingGuideHref,
    label: "Contributing Guide",
    icon: (
      <path
        d="M12 6a8 8 0 0 0-9-2v14a9 9 0 0 1 9 2 9 9 0 0 1 9-2V4a8 8 0 0 0-9 2Zm0 0v14"
        fill="none"
        stroke="currentColor"
        strokeWidth="2"
        strokeLinejoin="round"
      />
    ),
  },
];

export default function CommunityLinks() {
  return (
    <div className="flex flex-wrap items-center gap-x-3 gap-y-1.5 text-sm">
      <span className="text-neutral-600 dark:text-neutral-400">
        Get involved:
      </span>
      <ul className="flex flex-wrap gap-1.5">
        {links.map(({ href, label, viewBox = "0 0 24 24", icon }) => (
          <li key={href}>
            <CompactLink href={href}>
              <svg
                width="14"
                height="14"
                viewBox={viewBox}
                fill="currentColor"
                className="shrink-0"
                aria-hidden="true"
                focusable="false"
              >
                {icon}
              </svg>
              {label}
            </CompactLink>
          </li>
        ))}
      </ul>
    </div>
  );
}
