import { useEffect, useId, useState } from 'react';

import FieldError from '@/components/FieldError';
import Icon from '@/components/Icon';
import { compressPhoto } from '@/lib/image';

interface Props {
    label: string;
    hint?: string;
    value: File | null;
    onChange: (file: File | null) => void;
    error?: string;
    optional?: boolean;
}

/** JPG/PNG picker with preview; the file is shrunk in the browser before it is kept. */
export default function PhotoInput({ label, hint, value, onChange, error, optional = false }: Props) {
    const id = useId();
    const [preview, setPreview] = useState<string | null>(null);
    const [busy, setBusy] = useState(false);

    useEffect(() => {
        if (!value) {
            setPreview(null);
            return;
        }
        const url = URL.createObjectURL(value);
        setPreview(url);
        return () => URL.revokeObjectURL(url);
    }, [value]);

    return (
        <div>
            <span className="field-label">
                {label} {optional && <span className="font-semibold text-muted">(opsional)</span>}
            </span>
            <div
                className={`flex items-center gap-3.5 rounded-lg border-[1.5px] border-dashed p-3 ${error ? 'border-danger bg-danger-wash' : 'border-line-dashed bg-surface-2'}`}
            >
                {preview ? (
                    <img src={preview} alt="" className="size-20 shrink-0 rounded-md object-cover" />
                ) : (
                    <span className="grid size-20 shrink-0 place-items-center rounded-md bg-white text-muted">
                        <Icon name="upload" />
                    </span>
                )}
                <div className="flex min-w-0 flex-col items-start gap-1.5">
                    <label htmlFor={id} className="btn btn-ghost btn-sm">
                        {busy && <span className="spin" />}
                        {value ? 'Ganti foto' : 'Pilih foto'}
                    </label>
                    <input
                        id={id}
                        type="file"
                        accept="image/jpeg,image/png"
                        className="sr-only"
                        onChange={async (event) => {
                            const file = event.target.files?.[0] ?? null;
                            event.target.value = '';
                            if (!file) return;
                            setBusy(true);
                            onChange(await compressPhoto(file));
                            setBusy(false);
                        }}
                    />
                    {value && optional && (
                        <button type="button" className="btn-link danger" onClick={() => onChange(null)}>
                            Hapus
                        </button>
                    )}
                    <span className="text-cap text-muted">{hint ?? 'JPG atau PNG, maksimal 5 MB.'}</span>
                </div>
            </div>
            <FieldError message={error} />
        </div>
    );
}
