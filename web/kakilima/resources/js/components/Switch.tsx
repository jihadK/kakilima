interface Props {
    checked: boolean;
    onChange: (checked: boolean) => void;
    label: string;
    disabled?: boolean;
    showLabel?: boolean;
    /** Accessible name when the visible label alone is ambiguous (e.g. "Tersedia" in a table row). */
    ariaLabel?: string;
    id?: string;
}

export default function Switch({
    checked,
    onChange,
    label,
    disabled = false,
    showLabel = false,
    ariaLabel,
    id,
}: Props) {
    return (
        <button
            id={id}
            type="button"
            role="switch"
            aria-checked={checked}
            aria-label={ariaLabel ?? (showLabel ? undefined : label)}
            disabled={disabled}
            onClick={() => onChange(!checked)}
            className="inline-flex min-h-9 cursor-pointer items-center gap-2.5 border-0 bg-transparent p-0 text-left text-sm font-bold disabled:cursor-not-allowed disabled:opacity-60"
        >
            <span className="switch-track" />
            {showLabel && <span>{label}</span>}
        </button>
    );
}
