import { useId, type CSSProperties } from "react";
import { glassOf, insideOf, SHAPES, shineOf, surfaceOf, type ShapeName } from "../shapes";
import styles from "./Bottle.module.css";

const MIST = [
  [-34, -16],
  [-24, -30],
  [-9, -40],
  [9, -40],
  [24, -30],
  [34, -16],
] as const;

const DROP = "M0 -7 C0 -7 5 0 5 3 A5 4.6 0 0 1 -5 3 C-5 0 0 -7 0 -7Z";

export interface BottleProps {
  shape: ShapeName;
  scale?: number;
  percent: number;
  label?: string;
  isLit?: boolean;
  isWaving?: boolean;
  isLate?: boolean;
  isLifted?: boolean;
  drops?: number;
  parties?: number;
}

function drawWave(w: number, h: number, a: number) {
  const c = `c${w * 0.18} ${a} ${w * 0.32} ${a} ${w * 0.5} 0 s${w * 0.32} ${-a} ${w * 0.5} 0`;
  return `M0 0 ${c} ${c} V${h} H0Z`;
}

function renderDot(m: (typeof MIST)[number], i: number) {
  const s = { "--x": `${m[0]}px`, "--y": `${m[1]}px`, "--late": `${0.05 + (i % 3) * 0.12}s` };
  return <circle key={i} className={styles.dot} r="2.4" style={s as CSSProperties} />;
}

export function Bottle({
  shape,
  scale = 1,
  percent,
  label,
  isLit = false,
  isWaving = false,
  isLate = false,
  isLifted = false,
  drops = 0,
  parties = 0,
}: BottleProps) {
  const id = useId();
  const s = SHAPES[shape];
  const g = glassOf(s);
  const n = insideOf(s);
  const x = s.width / 2;
  const surface = Math.min(surfaceOf(s, percent), n.top + n.height - 1);
  const neck = s.capWidth * 0.6;
  const wave = s.width * 0.07;
  const e = shineOf(s);
  const c = [
    styles.bottle,
    shape === "flask" ? styles.due : "",
    isLit ? styles.lit : "",
    isWaving ? styles.waving : "",
    isLate ? styles.late : "",
    isLifted ? styles.lifted : "",
    percent > 0 ? "" : styles.empty,
  ];
  const size = { "--w": s.width * scale, "--h": s.height * scale };
  const glass = { x: 0.5, y: g.top, width: s.width - 1, height: g.height - 0.5, rx: s.corner };
  return (
    <svg
      className={c.join(" ")}
      style={size as CSSProperties}
      viewBox={`0 0 ${s.width} ${s.height}`}
      role={label ? "img" : undefined}
      aria-label={label}
      aria-hidden={label ? undefined : true}
    >
      <defs>
        <linearGradient id={`${id}l`} gradientUnits="userSpaceOnUse" x2="0" y2={n.top + n.height - surface}>
          <stop className={styles.top} />
          <stop className={styles.deep} offset="1" />
        </linearGradient>
        <linearGradient id={`${id}g`} x2="1" y2="1">
          <stop stopColor="#fff" stopOpacity="0.5" />
          <stop offset="0.45" stopColor="#fff" stopOpacity="0.14" />
          <stop offset="1" stopColor="#fff" stopOpacity="0.32" />
        </linearGradient>
        <linearGradient
          id={`${id}s`}
          gradientUnits="userSpaceOnUse"
          x1={e.x}
          y1={e.bottom}
          x2={e.right}
          y2={e.y}
        >
          <stop stopColor="#fff" stopOpacity="0" />
          <stop offset="0.5" stopColor="#fff" stopOpacity="0.14" />
          <stop offset="1" stopColor="#fff" stopOpacity="0" />
        </linearGradient>
        <linearGradient id={`${id}c`}>
          <stop className={styles.side} />
          <stop className={styles.middle} offset="0.35" />
          <stop className={styles.end} offset="1" />
        </linearGradient>
        <clipPath id={`${id}k`}>
          <rect x={n.x} y={n.top} width={n.width} height={n.height} rx={n.corner} />
        </clipPath>
      </defs>
      <rect
        className={styles.neck}
        x={x - neck / 2}
        y={s.capHeight}
        width={neck}
        height={g.top - s.capHeight + 0.5}
      />
      <rect
        className={styles.cap}
        x={x - s.capWidth / 2}
        width={s.capWidth}
        height={s.capHeight}
        rx={s.capHeight * 0.2}
        fill={`url(#${id}c)`}
      />
      <rect {...glass} fill="#fff" fillOpacity="0.035" />
      <path
        className={styles.shine}
        d={`M${e.x} ${e.bottom} V${e.y + e.ry} A${e.rx} ${e.ry} 0 0 1 ${e.x + e.rx} ${e.y} H${e.right}`}
        fill="none"
        stroke={`url(#${id}s)`}
      />
      <g clipPath={`url(#${id}k)`}>
        <g
          className={styles.liquid}
          style={{ transform: `translateY(${surface}px)` }}
        >
          <path className={styles.back} d={drawWave(s.width, s.height, -wave)} />
          <path
            className={styles.front}
            d={drawWave(s.width, s.height, wave)}
            fill={`url(#${id}l)`}
          />
        </g>
        {drops > 0 && (
          <g transform={`translate(${x} ${n.top})`}>
            <path key={drops} className={styles.drop} d={DROP} />
          </g>
        )}
      </g>
      <rect {...glass} className={styles.glass} fill="none" stroke={`url(#${id}g)`} />
      {parties > 0 && (
        <g key={parties} transform={`translate(${x} ${s.capHeight})`}>
          {MIST.map(renderDot)}
        </g>
      )}
    </svg>
  );
}
