import { Select } from "@base-ui/react/select";
import { Check } from "lucide-react";
import { useRef } from "react";

interface Props {
  topics: { value: string; label: string }[];
}

export default function ExampleTopicSelect({ topics }: Props) {
  const trigger = useRef<HTMLButtonElement>(null);
  const items = [{ value: "", label: "All topics" }, ...topics];

  return (
    <Select.Root
      items={items}
      defaultValue=""
      modal={false}
      onValueChange={(value) =>
        trigger.current?.dispatchEvent(
          new CustomEvent("example-topic-change", {
            bubbles: true,
            detail: value ?? "",
          }),
        )
      }
    >
      <div className="grid min-w-0 gap-1 text-sm">
        <Select.Label>Topic</Select.Label>
        <Select.Trigger
          ref={trigger}
          className="flex min-w-0 cursor-pointer items-center justify-between gap-2 rounded border bg-white px-3 py-2 text-left hover:bg-neutral-50 dark:bg-neutral-900 dark:hover:bg-neutral-800"
        >
          <Select.Value className="min-w-0 truncate" />
          <Select.Icon>
            <svg
              viewBox="0 0 16 16"
              className="size-4 shrink-0"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.5"
              strokeLinecap="round"
              strokeLinejoin="round"
              aria-hidden="true"
            >
              <path d="m4 6 4 4 4-4" />
            </svg>
          </Select.Icon>
        </Select.Trigger>
      </div>
      <Select.Portal>
        <Select.Positioner
          align="start"
          alignItemWithTrigger={false}
          sideOffset={4}
          className="z-20"
        >
          <Select.Popup className="max-h-[var(--available-height)] w-[var(--anchor-width)] overflow-y-auto rounded border bg-white p-1 shadow-lg dark:bg-neutral-900">
            <Select.List>
              {items.map(({ value, label }) => (
                <Select.Item
                  key={value}
                  value={value}
                  label={label}
                  className="grid cursor-default grid-cols-[minmax(0,1fr)_1rem] items-center gap-2 rounded-sm px-2 py-1.5 text-sm outline-none data-highlighted:bg-neutral-200 dark:data-highlighted:bg-neutral-800"
                >
                  <Select.ItemText>{label}</Select.ItemText>
                  <Select.ItemIndicator className="text-blue-600 dark:text-blue-400">
                    <Check className="size-4" aria-hidden="true" />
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
