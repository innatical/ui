import { Select } from "@base-ui/react/select";
import { Check, ChevronsUpDown } from "lucide-react";
import * as React from "react";

type Theme = "system" | "light" | "dark";

const themes: { value: Theme; label: string }[] = [
  { value: "system", label: "System" },
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
];

function applyTheme(theme: Theme) {
  const root = document.documentElement;
  if (theme === "system") delete root.dataset.theme;
  else root.dataset.theme = theme;

  try {
    if (theme === "system") localStorage.removeItem("gpui-theme");
    else localStorage.setItem("gpui-theme", theme);
  } catch {
    // Keep the current page usable when storage is unavailable.
  }
}

export default function ThemeSwitcher() {
  const [theme, setTheme] = React.useState<Theme>("system");

  React.useEffect(() => {
    const current = document.documentElement.dataset.theme;
    if (current === "light" || current === "dark") setTheme(current);
  }, []);

  return (
    <Select.Root
      items={themes}
      value={theme}
      modal={false}
      onValueChange={(value) => {
        if (!value) return;
        setTheme(value);
        applyTheme(value);
      }}
    >
      <Select.Trigger
        aria-label="Color theme"
        className="inline-flex min-h-7 cursor-pointer items-center gap-1.5 rounded-sm border bg-white/50 px-2 py-0.5 text-xs tracking-tight text-neutral-900 inset-shadow-[0_-2px_0] inset-shadow-black/8 hover:bg-neutral-100 hover:inset-shadow-none dark:bg-neutral-900 dark:text-neutral-100 dark:inset-shadow-black/60 dark:hover:bg-neutral-800"
      >
        <Select.Value />
        <Select.Icon className="text-neutral-500 dark:text-neutral-400">
          <ChevronsUpDown className="size-3" aria-hidden="true" />
        </Select.Icon>
      </Select.Trigger>
      <Select.Portal>
        <Select.Positioner
          side="top"
          align="end"
          alignItemWithTrigger={false}
          sideOffset={4}
          className="z-20"
        >
          <Select.Popup className="min-w-[var(--anchor-width)] rounded border bg-white p-1 shadow-lg dark:bg-neutral-900">
            <Select.List>
              {themes.map(({ value, label }) => (
                <Select.Item
                  key={value}
                  value={value}
                  label={label}
                  className="grid cursor-default grid-cols-[minmax(0,1fr)_0.75rem] items-center gap-3 rounded-sm px-2 py-1 text-xs outline-none data-highlighted:bg-neutral-200 dark:data-highlighted:bg-neutral-800"
                >
                  <Select.ItemText>{label}</Select.ItemText>
                  <Select.ItemIndicator className="text-blue-600 dark:text-blue-400">
                    <Check className="size-3" aria-hidden="true" />
                  </Select.ItemIndicator>
                </Select.Item>
              ))}
            </Select.List>
          </Select.Popup>
        </Select.Positioner>
      </Select.Portal>
    </Select.Root>
  );
}
