import { type InputHTMLAttributes, forwardRef } from "react";
import { cn } from "../../lib/cn";

type TextInputProps = InputHTMLAttributes<HTMLInputElement>;

// Design do dock: fill sutil, borda hairline, foco em ring de 2px no accent.
export const TextInput = forwardRef<HTMLInputElement, TextInputProps>(
  ({ className, ...props }, ref) => (
    <input
      ref={ref}
      className={cn(
        "h-8 w-full rounded-sm border border-hairline bg-field px-sm text-[14px] text-ink placeholder:text-text-faint outline-none focus:ring-2 focus:ring-accent",
        className,
      )}
      {...props}
    />
  ),
);
TextInput.displayName = "TextInput";
