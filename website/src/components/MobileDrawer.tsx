import { Drawer } from "@base-ui/react/drawer";
import {
  type MouseEvent,
  type ReactNode,
  useEffect,
  useRef,
  useState,
} from "react";

interface Props {
  label: string;
  media: string;
  iconOnly: boolean;
  children?: ReactNode;
}

export default function MobileDrawer({
  label,
  media,
  iconOnly,
  children,
}: Props) {
  const [open, setOpen] = useState(false);
  const destination = useRef<{ hash: string; heading: HTMLElement } | null>(
    null,
  );

  useEffect(() => {
    if (!open) return;
    const breakpoint = window.matchMedia(media);
    const closeOnDesktop = () => {
      if (!breakpoint.matches) setOpen(false);
    };
    closeOnDesktop();
    breakpoint.addEventListener("change", closeOnDesktop);
    return () => breakpoint.removeEventListener("change", closeOnDesktop);
  }, [open, media]);

  function followLink(event: MouseEvent<HTMLDivElement>) {
    if (
      event.defaultPrevented ||
      event.metaKey ||
      event.ctrlKey ||
      event.shiftKey ||
      event.altKey
    )
      return;
    const link = (event.target as Element).closest<HTMLAnchorElement>(
      "a[href]",
    );
    if (!link || (link.target && link.target !== "_self")) return;

    if (link.getAttribute("href")?.startsWith("#") && link.hash) {
      const heading = document.getElementById(
        decodeURIComponent(link.hash.slice(1)),
      );
      if (heading) {
        event.preventDefault();
        heading.tabIndex = -1;
        destination.current = { hash: link.hash, heading };
      }
    }
    setOpen(false);
  }

  function finishNavigation(isOpen: boolean) {
    if (isOpen || !destination.current) return;
    const target = destination.current;
    // Let the drawer release its modal focus trap and scroll lock first.
    requestAnimationFrame(() => {
      if (destination.current !== target || !target.heading.isConnected) return;
      if (location.hash !== target.hash)
        history.pushState(history.state, "", target.hash);
      target.heading.focus({ preventScroll: true });
      target.heading.scrollIntoView();
    });
  }

  return (
    <Drawer.Root
      open={open}
      onOpenChange={(nextOpen) => {
        if (nextOpen) destination.current = null;
        setOpen(nextOpen);
      }}
      onOpenChangeComplete={finishNavigation}
    >
      <Drawer.Trigger
        className={`inline-flex min-h-11 cursor-pointer items-center gap-2 text-sm text-neutral-700 dark:text-neutral-300 ${iconOnly ? "min-w-11 justify-center" : "px-4"}`}
        aria-label={iconOnly ? label : undefined}
      >
        {!iconOnly && label}
        <svg
          viewBox="0 0 16 16"
          className={iconOnly ? "size-5" : "size-4"}
          fill="none"
          stroke="currentColor"
          strokeWidth="1.5"
          strokeLinecap="round"
          strokeLinejoin="round"
          aria-hidden="true"
        >
          <path d={iconOnly ? "M2.5 4h11m-11 4h11m-11 4h11" : "m4 6 4 4 4-4"} />
        </svg>
      </Drawer.Trigger>
      <Drawer.Portal>
        <Drawer.Backdrop className="fixed inset-0 z-40 bg-black/45 opacity-[calc(1-var(--drawer-swipe-progress,0))] motion-safe:transition-opacity motion-safe:duration-200 data-starting-style:opacity-0 data-ending-style:opacity-0 data-swiping:duration-0 dark:bg-black/65" />
        <Drawer.Viewport className="fixed inset-0 z-40 flex items-end justify-center overflow-hidden">
          <Drawer.Popup
            finalFocus={() => destination.current === null}
            className="flex max-h-[85dvh] w-full max-w-xl translate-y-[var(--drawer-swipe-movement-y,0px)] flex-col rounded-t-xl border border-b-0 bg-neutral-100 shadow-xl outline-none motion-safe:transition-transform motion-safe:duration-200 motion-safe:data-starting-style:translate-y-full motion-safe:data-ending-style:translate-y-full data-swiping:duration-0 dark:bg-neutral-900"
          >
            <Drawer.Title className="sr-only">{label}</Drawer.Title>
            <div aria-hidden="true" className="shrink-0 touch-none py-2">
              <div className="mx-auto h-1 w-8 rounded-full bg-neutral-300 dark:bg-neutral-600" />
            </div>
            <Drawer.Content
              onClick={followLink}
              className="min-h-0 overflow-y-auto overscroll-contain [&_nav_a]:min-h-10 [&_nav_a]:content-center"
            >
              {children}
            </Drawer.Content>
            <div className="shrink-0 px-4 pb-[max(1rem,env(safe-area-inset-bottom))]">
              <Drawer.Close className="min-h-11 w-full cursor-pointer rounded border bg-white/50 px-4 text-sm hover:bg-neutral-200 dark:bg-neutral-950 dark:hover:bg-neutral-800">
                Close
              </Drawer.Close>
            </div>
          </Drawer.Popup>
        </Drawer.Viewport>
      </Drawer.Portal>
    </Drawer.Root>
  );
}
