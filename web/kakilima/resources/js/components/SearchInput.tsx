import Icon from '@/components/Icon';

export default function SearchInput({
    value,
    onChange,
    placeholder,
}: {
    value: string;
    onChange: (value: string) => void;
    placeholder: string;
}) {
    return (
        <div className="relative max-w-[380px] flex-[1_1_260px]">
            <Icon
                name="search"
                size="sm"
                className="pointer-events-none absolute top-1/2 left-3.5 -translate-y-1/2 text-muted"
            />
            <input
                type="search"
                className="inp pl-10"
                value={value}
                placeholder={placeholder}
                aria-label={placeholder}
                maxLength={60}
                onChange={(event) => onChange(event.target.value)}
            />
        </div>
    );
}
