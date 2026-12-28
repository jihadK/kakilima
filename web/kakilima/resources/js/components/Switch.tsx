interface Props {
    checked: boolean;
    onChange: (checked: boolean) => void;
    label: string;
    disabled?: boolean;
    showLabel?: boolean;
}

export default function Switch({ checked, onChange, label, disabled = false, showLabel = false }: Props) {
    return (
        <button
            type="button"
            role="switch"
            aria-checked={checked}
            aria-label={showLabel ? undefined : label}
            disabled={disabled}
            onClick={() => onChange(!checked)}
            className="inline-flex cursor-pointer items-center gap-2.5 border-0 bg-transparent p-0 text-sm font-bold disabled:cursor-not-allowed disabled:opacity-60"
        >
            <span className="switch-track" />
            {showLabel && <span>{label}</span>}
        </button>
    );
}
