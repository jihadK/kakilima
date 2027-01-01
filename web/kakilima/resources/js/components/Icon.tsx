import type { ReactElement } from 'react';

// Generated from doc/uiux/mockup/22-plan01-admin.html symbol sprite (static, no user data).
const icons = {
    dash: (
        <>
            <rect x="3" y="3" width="7" height="9" rx="1" />
            <rect x="14" y="3" width="7" height="5" rx="1" />
            <rect x="14" y="12" width="7" height="9" rx="1" />
            <rect x="3" y="16" width="7" height="5" rx="1" />
        </>
    ),
    store: (
        <>
            <path d="m2 7 4.4-4.4A2 2 0 0 1 7.8 2h8.4a2 2 0 0 1 1.4.6L22 7" />
            <path d="M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8" />
            <path d="M15 22v-4a2 2 0 0 0-2-2h-2a2 2 0 0 0-2 2v4" />
            <path d="M2 7h20v3a2 2 0 0 1-2 2 2.5 2.5 0 0 1-2-1 2.5 2.5 0 0 1-4 0 2.5 2.5 0 0 1-4 0 2.5 2.5 0 0 1-4 0 2.5 2.5 0 0 1-2 1 2 2 0 0 1-2-2Z" />
        </>
    ),
    users: (
        <>
            <path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2" />
            <circle cx="9" cy="7" r="4" />
            <path d="M22 21v-2a4 4 0 0 0-3-3.9M16 3.1a4 4 0 0 1 0 7.8" />
        </>
    ),
    receipt: (
        <>
            <path d="M4 2v20l2-1 2 1 2-1 2 1 2-1 2 1 2-1 2 1V2l-2 1-2-1-2 1-2-1-2 1-2-1-2 1Z" />
            <path d="M8 8h8M8 12h8M8 16h5" />
        </>
    ),
    tag: (
        <>
            <path d="M12.6 2.6A2 2 0 0 0 11.2 2H4a2 2 0 0 0-2 2v7.2a2 2 0 0 0 .6 1.4l8.7 8.7a2.4 2.4 0 0 0 3.4 0l6.6-6.6a2.4 2.4 0 0 0 0-3.4z" />
            <circle cx="7.5" cy="7.5" r="1" />
        </>
    ),
    flag: (
        <>
            <path d="M4 15s1-1 4-1 5 2 8 2 4-1 4-1V3s-1 1-4 1-5-2-8-2-4 1-4 1z" />
            <path d="M4 22v-7" />
        </>
    ),
    chart: (
        <>
            <path d="M3 3v18h18" />
            <path d="M18 17V9M13 17V5M8 17v-3" />
        </>
    ),
    sliders: (
        <>
            <path d="M21 4h-7M10 4H3M21 12h-9M8 12H3M21 20h-5M12 20H3M14 2v4M8 10v4M16 18v4" />
        </>
    ),
    logout: (
        <>
            <path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4" />
            <path d="m16 17 5-5-5-5M21 12H9" />
        </>
    ),
    'chev-left': (
        <>
            <path d="m15 18-6-6 6-6" />
        </>
    ),
    'chev-right': (
        <>
            <path d="m9 18 6-6-6-6" />
        </>
    ),
    search: (
        <>
            <circle cx="11" cy="11" r="8" />
            <path d="m21 21-4.3-4.3" />
        </>
    ),
    plus: (
        <>
            <path d="M5 12h14M12 5v14" />
        </>
    ),
    arrow: (
        <>
            <path d="M5 12h14M12 5l7 7-7 7" />
        </>
    ),
    clock: (
        <>
            <circle cx="12" cy="12" r="10" />
            <path d="M12 6v6l4 2" />
        </>
    ),
    'user-check': (
        <>
            <path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2" />
            <circle cx="9" cy="7" r="4" />
            <path d="m16 11 2 2 4-4" />
        </>
    ),
    'user-x': (
        <>
            <path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2" />
            <circle cx="9" cy="7" r="4" />
            <path d="m17 8 5 5M22 8l-5 5" />
        </>
    ),
    'user-plus': (
        <>
            <path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2" />
            <circle cx="9" cy="7" r="4" />
            <path d="M19 8v6M22 11h-6" />
        </>
    ),
    user: (
        <>
            <circle cx="12" cy="8" r="5" />
            <path d="M20 21a8 8 0 0 0-16 0" />
        </>
    ),
    shield: (
        <>
            <path d="M20 13c0 5-3.5 7.5-7.7 9a1 1 0 0 1-.6 0C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.2-2.7a1.2 1.2 0 0 1 1.6 0C14.5 3.8 17 5 19 5a1 1 0 0 1 1 1z" />
        </>
    ),
    alert: (
        <>
            <path d="m21.7 18-8-14a2 2 0 0 0-3.5 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.7-3" />
            <path d="M12 9v4M12 17h.01" />
        </>
    ),
    info: (
        <>
            <circle cx="12" cy="12" r="10" />
            <path d="M12 16v-4M12 8h.01" />
        </>
    ),
    check: (
        <>
            <path d="M20 6 9 17l-5-5" />
        </>
    ),
    'check-circle': (
        <>
            <circle cx="12" cy="12" r="10" />
            <path d="m9 12 2 2 4-4" />
        </>
    ),
    x: (
        <>
            <path d="M18 6 6 18M6 6l12 12" />
        </>
    ),
    chat: (
        <>
            <path d="M7.9 20A9 9 0 1 0 4 16.1L2 22Z" />
            <path d="M8 12h.01M12 12h.01M16 12h.01" />
        </>
    ),
    lock: (
        <>
            <rect x="3" y="11" width="18" height="11" rx="2" />
            <path d="M7 11V7a5 5 0 0 1 10 0v4" />
        </>
    ),
    eye: (
        <>
            <path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12Z" />
            <circle cx="12" cy="12" r="3" />
        </>
    ),
    'eye-off': (
        <>
            <path d="M10.7 5.1A10 10 0 0 1 12 5c6.5 0 10 7 10 7a17 17 0 0 1-2.2 3.2M6.6 6.6A17 17 0 0 0 2 12s3.5 7 10 7a9.7 9.7 0 0 0 5.4-1.6" />
            <path d="M9.9 9.9a3 3 0 0 0 4.2 4.2M2 2l20 20" />
        </>
    ),
    camera: (
        <>
            <path d="M14.5 4h-5L7 7H4a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V9a2 2 0 0 0-2-2h-3z" />
            <circle cx="12" cy="13" r="3" />
        </>
    ),
    star: (
        <>
            <path d="m12 2 3.1 6.3 6.9 1-5 4.9 1.2 6.8L12 17.8 5.8 21l1.2-6.8-5-4.9 6.9-1z" />
        </>
    ),
    moon: (
        <>
            <path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z" />
        </>
    ),
    stop: (
        <>
            <rect x="5" y="5" width="14" height="14" rx="2" />
        </>
    ),
    calendar: (
        <>
            <rect x="3" y="4" width="18" height="18" rx="2" />
            <path d="M16 2v4M8 2v4M3 10h18" />
        </>
    ),
    pencil: (
        <>
            <path d="M21.2 6.8a2.8 2.8 0 0 0-4-4L3.8 16.2a2 2 0 0 0-.5.8l-1.3 4.4a.5.5 0 0 0 .6.6l4.4-1.3a2 2 0 0 0 .8-.5Z" />
            <path d="m15 5 4 4" />
        </>
    ),
    trash: (
        <>
            <path d="M3 6h18M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" />
        </>
    ),
    upload: (
        <>
            <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
            <path d="m17 8-5-5-5 5M12 3v12" />
        </>
    ),
    copy: (
        <>
            <rect x="8" y="8" width="14" height="14" rx="2" />
            <path d="M4 16a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2" />
        </>
    ),
    history: (
        <>
            <path d="M3 12a9 9 0 1 0 9-9 9.8 9.8 0 0 0-6.7 2.7L3 8" />
            <path d="M3 3v5h5M12 7v5l4 2" />
        </>
    ),
    refresh: (
        <>
            <path d="M3 12a9 9 0 1 0 9-9 9.8 9.8 0 0 0-6.7 2.7L3 8" />
            <path d="M3 3v5h5" />
        </>
    ),
    grip: (
        <>
            <circle cx="9" cy="6" r="1" />
            <circle cx="15" cy="6" r="1" />
            <circle cx="9" cy="12" r="1" />
            <circle cx="15" cy="12" r="1" />
            <circle cx="9" cy="18" r="1" />
            <circle cx="15" cy="18" r="1" />
        </>
    ),
    phone: (
        <>
            <rect x="5" y="2" width="14" height="20" rx="2" />
            <path d="M12 18h.01" />
        </>
    ),
    pin: (
        <>
            <path d="M20 10c0 6-8 12-8 12s-8-6-8-12a8 8 0 0 1 16 0Z" />
            <circle cx="12" cy="10" r="3" />
        </>
    ),
    map: (
        <>
            <path d="M14.1 5.9 9.9 3.8a2 2 0 0 0-1.8 0L3.6 6a1 1 0 0 0-.6.9v13.4a1 1 0 0 0 1.4.9l4.1-2a2 2 0 0 1 1.8 0l4.2 2.1a2 2 0 0 0 1.8 0l4.1-2.1a1 1 0 0 0 .6-.9V4.7a1 1 0 0 0-1.4-.9l-4.1 2a2 2 0 0 1-1.8 0Z" />
            <path d="M15 5.8v15M9 3.2v15" />
        </>
    ),
    gerobak: (
        <>
            <rect x="9" y="5" width="12" height="9" rx="1.5" />
            <path d="M9 8H6.5L5 6" />
            <circle cx="12" cy="18" r="2" />
            <circle cx="18" cy="18" r="2" />
            <path d="M2 11h4M3 14.5h3" />
        </>
    ),
    'pin-lapak': (
        <>
            <path d="M18 8c0 4.5-6 9-6 9s-6-4.5-6-9a6 6 0 0 1 12 0" />
            <circle cx="12" cy="8" r="2" />
            <path d="M8.7 15H5l-3 6h20l-3-6h-3.7" />
        </>
    ),
    keduanya: (
        <>
            <path d="M9 7.5c0 3-4 6-4 6s-4-3-4-6a4 4 0 0 1 8 0" />
            <circle cx="5" cy="7.5" r="1.3" />
            <rect x="13" y="9" width="9" height="7" rx="1.2" />
            <path d="M13 11h-2" />
            <circle cx="15" cy="19" r="1.6" />
            <circle cx="20" cy="19" r="1.6" />
        </>
    ),
    mangkuk: (
        <>
            <path d="M3 11h18a9 9 0 0 1-18 0Z" />
            <path d="M8 21h8" />
            <path d="M9 7c0-1.5 1.5-1.5 1.5-3M13.5 7c0-1.5 1.5-1.5 1.5-3" />
        </>
    ),
    sate: (
        <>
            <path d="m3 21 18-18" />
            <rect x="6.5" y="12.5" width="4" height="4" rx="1" transform="rotate(-45 8.5 14.5)" />
            <rect x="10" y="9" width="4" height="4" rx="1" transform="rotate(-45 12 11)" />
            <rect x="13.5" y="5.5" width="4" height="4" rx="1" transform="rotate(-45 15.5 7.5)" />
        </>
    ),
    gorengan: (
        <>
            <path d="M3 19 12 5l9 14Z" />
            <path d="M10 14h.01M13 11h.01M14 16h.01" />
        </>
    ),
    gelas: (
        <>
            <path d="M6 4h12l-1.6 16a2 2 0 0 1-2 1.8H9.6a2 2 0 0 1-2-1.8Z" />
            <path d="M6.6 10h10.8" />
            <path d="M14 4l2-3" />
        </>
    ),
    sayur: (
        <>
            <path d="M11 20A7 7 0 0 1 9.8 6.1C15.5 5 17 4.5 19 2c1 2 2 4.2 2 8 0 5.5-4.8 10-10 10Z" />
            <path d="M2 21c0-3 1.9-5.4 5.1-6C9.5 14.5 12 13 13 12" />
        </>
    ),
    roti: (
        <>
            <path d="M5 11a4 4 0 0 1 0-8h14a4 4 0 0 1 0 8v8a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2Z" />
        </>
    ),
    kopi: (
        <>
            <path d="M4 9h13v5a5 5 0 0 1-5 5H9a5 5 0 0 1-5-5Z" />
            <path d="M17 11h1a3 3 0 0 1 0 6h-1" />
            <path d="M8 2v4M12 2v4" />
        </>
    ),
} satisfies Record<string, ReactElement>;

export type IconName = keyof typeof icons;

interface Props {
    name: IconName;
    size?: 'md' | 'sm' | 'xs';
    className?: string;
}

export default function Icon({ name, size = 'md', className = '' }: Props) {
    const sizeClass = size === 'md' ? '' : size === 'sm' ? 'icon-sm' : 'icon-xs';
    return (
        <svg
            className={`icon ${sizeClass} ${className}`.trim()}
            viewBox="0 0 24 24"
            aria-hidden="true"
            focusable="false"
        >
            {icons[name]}
        </svg>
    );
}
