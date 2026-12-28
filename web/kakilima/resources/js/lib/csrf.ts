/** Token for requests sent outside Inertia (keepalive `fetch` when the tab closes). */
export function csrfHeaders(): Record<string, string> {
    const cookie = document.cookie.split('; ').find((entry) => entry.startsWith('XSRF-TOKEN='));
    if (cookie) {
        return { 'X-XSRF-TOKEN': decodeURIComponent(cookie.slice('XSRF-TOKEN='.length)) };
    }
    const meta = document.querySelector<HTMLMetaElement>('meta[name="csrf-token"]');
    return meta ? { 'X-CSRF-TOKEN': meta.content } : {};
}
