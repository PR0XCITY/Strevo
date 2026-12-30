const ICONS = {
  add: { size: 12, path: "M6 1.5v9M1.5 6h9" },
  less: { size: 12, path: "M2 6h8" },
  more: { size: 12, path: "M6 2v8M2 6h8" },
  left: { size: 12, path: "M8 2 4 6l4 4" },
  right: { size: 12, path: "m4 2 4 4-4 4" },
  close: { size: 10, path: "m2 2 6 6M8 2 2 8" },
  dots: { size: 16, path: "M3.5 8h.01M8 8h.01M12.5 8h.01" },
  settings: {
    size: 16,
    path: "M2 5h7M13 5h1M2 11h1M7 11h7M12.8 5a1.8 1.8 0 1 1-3.6 0 1.8 1.8 0 0 1 3.6 0M6.8 11a1.8 1.8 0 1 1-3.6 0 1.8 1.8 0 0 1 3.6 0",
  },
  timer: {
    size: 16,
    path: "M8 6.2V9l1.6 1.2M6.4 1.8h3.2M13.2 9A5.2 5.2 0 1 1 2.8 9a5.2 5.2 0 0 1 10.4 0",
  },
};

export type IconName = keyof typeof ICONS;

export function Icon({ name }: { name: IconName }) {
  const { size, path } = ICONS[name];
  return (
    <svg width={size} height={size} viewBox={`0 0 ${size} ${size}`} aria-hidden="true">
      <path
        d={path}
        fill="none"
        stroke="currentColor"
        strokeWidth={name === "dots" ? 2.2 : 1.4}
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}
