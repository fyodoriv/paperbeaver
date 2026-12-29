/** The one place that draws a tappable control: 44 px or more, with hover, press and focus motion. */
import { type HTMLMotionProps, motion } from "motion/react";
import { type ReactNode, forwardRef, useState } from "react";

type ButtonProps = HTMLMotionProps<"button"> & { kind?: "main" | "plain" | "quiet" | "option" };
const press = { whileHover: { y: -1 }, whileTap: { scale: 0.98 }, transition: { duration: 0.15 } };

export const Button = forwardRef<HTMLButtonElement, ButtonProps>(({ kind = "plain", className = "", ...rest }, ref) => (
  <motion.button
    ref={ref}
    type="button"
    className={`btn ${kind} ${className}`}
    {...(rest.disabled ? {} : press)}
    {...rest}
  />
));

export const Out = ({ href, children }: { href: string; children: ReactNode }) => (
  <a href={href} target="_blank" rel="noopener noreferrer">
    {children}
  </a>
);

export function Copy({ text, label }: { text: string; label: string }) {
  const [said, setSaid] = useState("");
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(text);
      setSaid("Copied");
    } catch {
      setSaid("Select the text and copy it");
    }
  };
  return (
    <span className="copy">
      <code>{text}</code>
      <Button kind="quiet" aria-label={label} onClick={copy}>
        Copy
      </Button>
      <output>{said}</output>
    </span>
  );
}

export function Bar({ value, max, label }: { value: number; max: number; label: string }) {
  return <progress aria-label={label} value={value} max={Math.max(1, max)} />;
}

/** A loon on a lake: the checkered back, the white necklace and the red eye. */
export function Loon() {
  return (
    <svg viewBox="0 0 320 170" role="img" aria-label="A loon on a lake" className="loon">
      <path className="hill far" d="M0 78 Q50 40 104 70 T214 58 T320 74 V110 H0Z" />
      <path className="hill" d="M-700 100 Q-520 78 -340 96 T0 92 Q70 66 150 90 T320 84 V112 H-700Z" />
      <rect className="water" x="-700" y="104" width="1020" height="66" />
      <path className="shine" d="M18 122h70M210 118h84M40 148h48M236 146h60" />
      <path className="mirror" d="M92 126 Q160 164 250 126Z" />
      <path
        className="black"
        d="M78 122 Q86 92 134 90 Q150 90 158 84 Q172 72 170 54 Q170 30 194 28 Q212 27 218 42 L250 50 L218 54 Q216 70 214 84 Q214 122 178 126 H100 Q84 126 78 122Z"
      />
      <path
        className="white"
        d="M100 126 Q150 132 192 122 Q206 114 212 100 Q196 114 168 116 Q126 118 84 118 Q88 126 100 126Z"
      />
      <path className="white" d="M171 66 Q190 74 215 66 L214 74 Q190 82 168 74Z" />
      <path
        className="white"
        d="M98 109h6v3h-6zM108 109h6v3h-6zM118 109h6v3h-6zM128 109h6v3h-6zM138 109h6v3h-6zM148 109h6v3h-6zM158 109h6v3h-6zM103 103h6v3h-6zM113 103h6v3h-6zM123 103h6v3h-6zM133 103h6v3h-6zM143 103h6v3h-6zM153 103h6v3h-6zM108 97h6v3h-6zM118 97h6v3h-6zM128 97h6v3h-6zM138 97h6v3h-6zM148 97h6v3h-6z"
      />
      <circle className="eye" cx="203" cy="42" r="3.6" />
    </svg>
  );
}
