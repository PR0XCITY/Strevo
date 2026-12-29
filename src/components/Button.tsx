import type { ButtonHTMLAttributes } from "react";
import styles from "./Button.module.css";

interface Props extends ButtonHTMLAttributes<HTMLButtonElement> {
  kind?: "primary" | "outline" | "blue" | "plain" | "orange";
  size?: "small" | "medium" | "large";
}

export function Button({
  kind = "outline",
  size = "medium",
  type = "button",
  className = "",
  ...rest
}: Props) {
  const c = [styles.button, styles[kind], styles[size], className].join(" ");
  return <button type={type} className={c} {...rest} />;
}
