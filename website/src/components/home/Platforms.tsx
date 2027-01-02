import { PreviewCard } from "@base-ui/react/preview-card";
import CompactLink from "@/components/CompactLink";
import PlatformIcon from "./PlatformIcon";

const previews = "https://cdn.zed.dev/gpui.rs/supported-platform-previews";

const platforms = [
  {
    id: "macos",
    name: "macOS",
    backend: "Metal",
    app: "Sonora",
    // https://sonorahq.org/
    screenshotHeight: 682,
  },
  {
    id: "windows",
    name: "Windows",
    backend: "DirectX 11",
    app: "OpenLogi",
    // https://github.com/AprilNEA/OpenLogi/pull/93
    screenshotHeight: 780,
  },
  {
    id: "linux",
    name: "Linux",
    backend: "wgpu on X11 or Wayland",
    app: "GitComet",
    // https://gitcomet.dev/features/
    screenshotHeight: 619,
  },
  {
    id: "web",
    name: "Web",
    backend: "wgpu in WebAssembly",
    app: "Delta",
    // Web illustration from https://delta.dev/
    screenshotHeight: 653,
  },
] as const;

type Platform = (typeof platforms)[number];

export default function Platforms() {
  return (
    <div className="mt-6 flex flex-wrap items-center gap-x-3 gap-y-1.5 text-sm">
      <span className="text-neutral-600 dark:text-neutral-400">Runs on</span>
      <PreviewCard.Root<Platform>>
        {({ payload }) => (
          <>
            <ul
              aria-label="Supported platforms"
              className="grid grid-cols-2 gap-1.5 min-[23rem]:flex min-[23rem]:flex-wrap"
            >
              {platforms.map((platform) => (
                <li key={platform.id}>
                  <PreviewCard.Trigger
                    href={`/docs/platforms/${platform.id}/`}
                    payload={platform}
                    delay={250}
                    render={
                      <CompactLink className="w-full data-popup-open:border-neutral-500 data-popup-open:bg-neutral-100 dark:data-popup-open:bg-neutral-800" />
                    }
                  >
                    <PlatformIcon name={platform.id} />
                    {platform.name}
                  </PreviewCard.Trigger>
                </li>
              ))}
              <li className="col-span-2 inline-flex min-h-8 items-center gap-1.5 justify-self-start rounded-sm border border-dashed px-2 text-xs text-neutral-600 dark:text-neutral-400">
                <PlatformIcon name="ios" />
                iOS (experimental)
              </li>
            </ul>
            <PreviewCard.Portal>
              <PreviewCard.Positioner
                sideOffset={8}
                collisionPadding={12}
                className="z-20"
              >
                <PreviewCard.Popup className="w-96 max-w-[var(--available-width)] overflow-hidden rounded-lg border bg-white shadow-xl dark:bg-neutral-900">
                  {payload && (
                    <>
                      <div className="bg-neutral-100 p-3 dark:bg-neutral-950">
                        <img
                          src={`${previews}/${payload.id}.webp`}
                          width={1100}
                          height={payload.screenshotHeight}
                          alt=""
                          decoding="async"
                          className="block h-auto w-full rounded-sm shadow-sm"
                        />
                      </div>
                      <div className="border-t px-3 py-2 text-sm">
                        <p>
                          {payload.app}{" "}
                          <span className="opacity-80">rendered via</span>{" "}
                          {payload.backend}
                        </p>
                      </div>
                    </>
                  )}
                </PreviewCard.Popup>
              </PreviewCard.Positioner>
            </PreviewCard.Portal>
          </>
        )}
      </PreviewCard.Root>
    </div>
  );
}
