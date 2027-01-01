export interface LocalToast {
    kind: 'success' | 'error' | 'info';
    /** Bold first sentence ("Es jeruk ditambahkan."). */
    title?: string;
    message: string;
    action?: { label: string; run: () => void };
}

export const TOAST_EVENT = 'kl:toast';

/**
 * Toast raised by a page (e.g. with a "Batalkan" action). It wins over the server's flash toast of
 * the same request, whichever of the two arrives first.
 */
export function showToast(toast: LocalToast): void {
    window.dispatchEvent(new CustomEvent<LocalToast>(TOAST_EVENT, { detail: toast }));
}
