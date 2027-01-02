/** The one place that draws a tappable control: 44 px or more, with hover, press and focus motion. */
import { type HTMLMotionProps, m } from "motion/react";
import { forwardRef, type ReactNode, useState } from "react";

type ButtonProps = HTMLMotionProps<"button"> & { kind?: "main" | "plain" | "quiet" | "option" };
// CSS changes colour on hover. Moving the hit area would drop the pointer at the bottom edge.
const press = { whileTap: { scale: 0.98 }, transition: { duration: 0.15 } };

export const Button = forwardRef<HTMLButtonElement, ButtonProps>(({ kind = "plain", className = "", ...rest }, ref) => (
  <m.button
    ref={ref}
    type="button"
    className={`btn ${kind} ${className}`}
    {...(rest.disabled ? {} : press)}
    {...rest}
  />
));

/** A mock answer can change. Native radios support arrow keys and one tab stop per group. */
export function RadioOption({
  checked,
  onChange,
  children,
}: {
  checked: boolean;
  onChange: () => void;
  children: ReactNode;
}) {
  return (
    <label className={`btn option${checked ? " picked" : ""}`}>
      <input
        type="radio"
        name="answer"
        checked={checked}
        onClick={(e) => e.currentTarget.focus({ preventScroll: true })}
        onChange={onChange}
      />
      {children}
    </label>
  );
}

/** A link to a page of this app. A new tab, a new window and "copy link" work as on any site. */
export function Go<T extends string>({
  to,
  go,
  kind = "quiet",
  ...rest
}: Omit<HTMLMotionProps<"a">, "href" | "onClick"> & { to: T; go: (to: T) => void; kind?: "quiet" | "option" }) {
  return (
    <m.a
      className={`btn ${kind}`}
      href={`#${to}`}
      onClick={(e) => {
        if (e.button || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
        e.preventDefault();
        go(to);
      }}
      {...press}
      {...rest}
    />
  );
}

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

/** A beaver on its log, holding a form with one line ticked in red. */
export function Beaver() {
  return (
    <svg viewBox="0 0 320 170" role="img" aria-label="A beaver holding a form" className="mascot">
      <path className="hill far" d="M0 78 Q50 40 104 70 T214 58 T320 74 V110 H0Z" />
      <path className="hill" d="M-700 100 Q-520 78 -340 96 T0 92 Q70 66 150 90 T320 84 V112 H-700Z" />
      <rect className="water" x="-700" y="104" width="1020" height="66" />
      <path className="shine" d="M12 126h40M268 122h44M22 156h60M232 158h56" />
      <path className="tail" d="M112 120 Q84 100 56 108 Q38 116 50 128 Q78 140 116 134Z" />
      <path className="weave" d="M58 112l16 20M72 107l18 27M88 107l14 26M54 126l24-18M70 133l26-22M90 134l18-15" />
      <rect className="log" x="78" y="130" width="172" height="17" rx="8.5" />
      <ellipse className="cut" cx="242" cy="138.5" rx="6" ry="8.5" />
      <path className="fur" d="M108 134 Q94 86 126 62 Q160 44 188 66 Q208 90 198 134Z" />
      <path className="belly" d="M140 134 Q134 96 164 86 Q190 92 188 134Z" />
      <circle className="fur" cx="138" cy="27" r="9" />
      <circle className="belly" cx="138" cy="28" r="4" />
      <path className="fur" d="M128 48 Q128 20 162 18 Q196 20 200 46 Q200 72 166 74 Q130 74 128 48Z" />
      <ellipse className="belly" cx="184" cy="54" rx="20" ry="14" />
      <ellipse className="black" cx="195" cy="45" rx="7.5" ry="5" />
      <circle className="black" cx="170" cy="38" r="4" />
      <circle className="white" cx="171.5" cy="36.5" r="1.4" />
      <path className="white" d="M182 65h6.5v10h-6.5zM189.5 65h6.5v10h-6.5z" />
      <path className="white" d="M184 84 L234 78 L240 126 L190 132Z" />
      <path className="line" d="M208 91l20-2.4M209.5 103l20-2.4M211 115l20-2.4" />
      <path className="tick" d="M193.5 93l3.5 3.5 6-8" />
      <path className="paw" d="M150 98 Q172 92 194 104" />
      <ellipse className="fur" cx="128" cy="133" rx="17" ry="7" />
      <ellipse className="fur" cx="180" cy="134" rx="17" ry="7" />
    </svg>
  );
}
