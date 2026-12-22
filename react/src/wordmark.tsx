import Logo from "./logo";

export function Wordmark({
  product,
  nameClassName,
}: {
  product?: string;
  nameClassName?: string;
}) {
  return (
    <span className="font-display inline-block text-[1.75rem] leading-none whitespace-nowrap">
      <Logo
        seam={26}
        className="mr-[0.2em] inline-block h-[0.84em] w-auto align-[-0.06em] text-inndigo"
      />
      {!product ? (
        <span className={nameClassName}>innatical</span>
      ) : (
        <>
          <span className={`font-medium text-[color-mix(in_oklch,currentColor_88%,var(--color-inndigo))] ${nameClassName ?? ""}`}>innatical</span>
          <span>{product}</span>
        </>
      )}
    </span>
  );
}
