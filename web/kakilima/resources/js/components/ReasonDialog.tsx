import { Form } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';

import FieldError from '@/components/FieldError';
import Modal from '@/components/Modal';
import type { Reason } from '@/types';

interface Props {
    open: boolean;
    onClose: () => void;
    title: string;
    action: string;
    reasons: Reason[];
    submitLabel: string;
    intro?: ReactNode;
    noteLabel?: string;
    danger?: boolean;
}

/** Reason picker from `reason_options` + optional note (LAINNYA needs a note). */
export default function ReasonDialog({
    open,
    onClose,
    title,
    action,
    reasons,
    submitLabel,
    intro,
    noteLabel = 'Catatan (opsional)',
    danger = true,
}: Props) {
    const [code, setCode] = useState('');

    return (
        <Modal open={open} title={title} onClose={onClose}>
            <Form
                action={action}
                method="post"
                options={{ preserveScroll: true }}
                onSuccess={() => {
                    setCode('');
                    onClose();
                }}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        {intro && <div className="text-sm text-muted">{intro}</div>}
                        <fieldset className="m-0 flex flex-col gap-2 border-0 p-0">
                            <legend className="field-label">Alasan</legend>
                            {reasons.map((reason) => (
                                <label
                                    key={reason.code}
                                    className={`flex min-h-11 cursor-pointer items-center gap-3 rounded-md border-[1.5px] px-3.5 text-sm font-semibold ${
                                        code === reason.code ? 'border-primary bg-primary-soft' : 'border-line'
                                    }`}
                                >
                                    <input
                                        type="radio"
                                        name="reason_code"
                                        value={reason.code}
                                        checked={code === reason.code}
                                        onChange={() => setCode(reason.code)}
                                        className="size-[18px] accent-primary"
                                    />
                                    {reason.label}
                                </label>
                            ))}
                            <FieldError message={errors.reason_code} />
                        </fieldset>
                        <div>
                            <label className="field-label" htmlFor="reason-note">
                                {code === 'LAINNYA' ? 'Catatan (wajib)' : noteLabel}
                            </label>
                            <textarea
                                id="reason-note"
                                name="note"
                                maxLength={255}
                                className={`inp ${errors.note ? 'err' : ''}`}
                            />
                            <FieldError message={errors.note} />
                        </div>
                        <div className="flex flex-wrap justify-end gap-2.5">
                            <button type="button" className="btn btn-ghost" onClick={onClose}>
                                Batal
                            </button>
                            <button
                                type="submit"
                                className={`btn ${danger ? 'btn-danger' : 'btn-primary'}`}
                                disabled={processing || code === ''}
                            >
                                {processing && <span className="spin" />}
                                {submitLabel}
                            </button>
                        </div>
                    </>
                )}
            </Form>
        </Modal>
    );
}
