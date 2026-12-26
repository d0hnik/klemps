type SettingsRowProps<T extends string | boolean> = {
  label: string;
  value: T;
  options: {
    label: string;
    value: T;
  }[];
  onChange: (value: T) => void;
  disabled?: boolean;
};

export function SettingsRow<T extends string | boolean>({
  label,
  value,
  options,
  onChange,
  disabled = false,
}: SettingsRowProps<T>) {
  return (
    <div className="flex w-full items-center justify-between border-b border-[var(--color-panel)] pb-2">
      <p className="text-2xl">{label}</p>

      <div className="flex flex-wrap gap-3" role="group" aria-label={label}>
        {options.map((option) => (
          <button
            key={String(option.value)}
            type="button"
            disabled={disabled}
            aria-pressed={value === option.value}
            onClick={() => onChange(option.value)}
            className={`
              secondary-pixel-corners
              cursor-pointer px-3 text-2xl text-white
              disabled:cursor-not-allowed disabled:opacity-50
              ${
                value === option.value
                  ? "bg-[var(--color-green)]"
                  : "bg-[var(--color-border)]"
              }
            `}
          >
            {option.label}
          </button>
        ))}
      </div>
    </div>
  );
}
