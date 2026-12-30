import type { ButtonHTMLAttributes } from "react";
import styles from "./Button.module.css";

interface Props extends ButtonHTMLAttributes<HTMLButtonElement> {
  kind?: "main" | "soft" | "plain";
  isWide?: boolean;
}

export function Button({
  kind = "soft",
  isWide = false,
  type = "button",
  className = "",
  ...rest
}: Props) {
  const c = [styles.button, styles[kind], isWide ? styles.wide : "", className].join(" ");
  return <button type={type} className={c} {...rest} />;
}
