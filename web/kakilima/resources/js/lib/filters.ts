import { router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

type FilterValues = Record<string, string | number | null | undefined>;

function clean(values: FilterValues): Record<string, string | number> {
    const out: Record<string, string | number> = {};
    for (const [key, value] of Object.entries(values)) {
        if (value !== null && value !== undefined && value !== '') out[key] = value;
    }
    return out;
}

/**
 * Server-side filters kept in the URL query string. Text search waits 350 ms after typing stops;
 * select changes apply at once. Page resets to 1 on every change.
 */
export function useFilters<T extends FilterValues>(url: string, initial: T) {
    const [values, setValues] = useState<T>(initial);
    const timer = useRef<number | undefined>(undefined);

    const visit = (next: T) => {
        router.get(url, clean(next), { preserveState: true, preserveScroll: true, replace: true });
    };

    const set = (key: keyof T, value: string, debounce = false) => {
        const next = { ...values, [key]: value };
        setValues(next);
        window.clearTimeout(timer.current);
        if (debounce) {
            timer.current = window.setTimeout(() => visit(next), 350);
        } else {
            visit(next);
        }
    };

    const reset = () => {
        const empty = Object.fromEntries(Object.keys(values).map((key) => [key, ''])) as T;
        setValues(empty);
        visit(empty);
    };

    useEffect(() => () => window.clearTimeout(timer.current), []);

    const active = Object.values(values).some((value) => value !== null && value !== undefined && value !== '');

    return { values, set, reset, active };
}
