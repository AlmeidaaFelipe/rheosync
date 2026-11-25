import { type ButtonHTMLAttributes, forwardRef } from "react";
import { cn } from "../../lib/cn";

type Variant = "primary" | "outline" | "pill-soft";

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: Variant;
}

// Design do dock: 32px, raio 6px, accent só no primário (texto em ink).
const variantClasses: Record<Variant, string> = {
  primary:
    "bg-primary text-on-primary hover:bg-primary-hover disabled:opacity-40 disabled:hover:bg-primary",
  outline:
    "bg-field text-ink border border-hairline hover:bg-hairline disabled:opacity-40",
  "pill-soft": "bg-field text-ink hover:bg-hairline disabled:opacity-40",
};

export const Button = forwardRef<HTMLButtonElement, ButtonProps>(
  ({ variant = "primary", className, disabled, ...props }, ref) => (
    <button
      ref={ref}
      disabled={disabled}
      className={cn(
        "inline-flex h-8 items-center justify-center whitespace-nowrap rounded-sm px-md text-[14px] font-medium leading-none transition-colors disabled:cursor-not-allowed",
        variantClasses[variant],
        className,
      )}
      {...props}
    />
  ),
);
Button.displayName = "Button";
