import type { ComponentPropsWithRef } from "react";

export default function CompactLink({
  className,
  ...props
}: ComponentPropsWithRef<"a">) {
  return (
    <a
      {...props}
      className={[
        "inline-flex min-h-8 items-center gap-1.5 rounded-sm border bg-white/70 px-2 text-xs text-neutral-800",
        "hover:border-neutral-500 hover:bg-neutral-100 focus-visible:bg-neutral-100",
        "dark:bg-neutral-900 dark:text-neutral-200 dark:hover:bg-neutral-800 dark:focus-visible:bg-neutral-800",
        className,
      ]
        .filter(Boolean)
        .join(" ")}
    />
  );
}
