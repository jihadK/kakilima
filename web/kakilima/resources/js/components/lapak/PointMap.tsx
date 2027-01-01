import { useEffect, useMemo, useRef, useState, type KeyboardEvent, type PointerEvent } from 'react';

import type { Point } from '@/lib/lapak';

/**
 * Peta skematis tanpa ubin dan tanpa kunci API (kunci Google Maps belum ada, KPT-148): titik-titik
 * diproyeksikan ke kotak berukuran tetap dengan skala meter, kisi tipis, dan skala jarak. Jalan
 * tidak digambar supaya Admin tidak mengira itu peta sungguhan; pengecekan lokasi lewat tautan
 * "Cek di Google Maps". Bentuk pin = DESIGN_SYSTEM §12.4 (Mangkal cokelat, Keliling oranye).
 */

export interface MapPin extends Point {
    id: string | number;
    label?: string;
    kind: 'mangkal' | 'keliling';
    faded?: boolean;
    title?: string;
}

export interface MapCircle extends Point {
    radiusM: number;
}

interface Props {
    pins: MapPin[];
    circles?: MapCircle[];
    /** Editable point (W14 panel). */
    picked?: Point | null;
    onPick?: (point: Point) => void;
    onPinClick?: (id: string | number) => void;
    ariaLabel: string;
    hint?: string;
}

const W = 400;
const H = 240;
const M_PER_DEG_LAT = 111_320;

interface Frame {
    lat: number;
    lng: number;
    /** metres per SVG unit */
    mpu: number;
}

function frameOf(points: Point[]): Frame | null {
    if (points.length === 0) return null;
    const lats = points.map((p) => p.lat);
    const lngs = points.map((p) => p.lng);
    const lat = (Math.min(...lats) + Math.max(...lats)) / 2;
    const lng = (Math.min(...lngs) + Math.max(...lngs)) / 2;
    const cos = Math.cos((lat * Math.PI) / 180);
    const spanY = (Math.max(...lats) - Math.min(...lats)) * M_PER_DEG_LAT;
    const spanX = (Math.max(...lngs) - Math.min(...lngs)) * M_PER_DEG_LAT * cos;
    const mpu = Math.max(spanX / (W * 0.7), spanY / (H * 0.62), 2.5);
    return { lat, lng, mpu };
}

function project(frame: Frame, p: Point) {
    const cos = Math.cos((frame.lat * Math.PI) / 180);
    return {
        x: W / 2 + ((p.lng - frame.lng) * M_PER_DEG_LAT * cos) / frame.mpu,
        y: H / 2 - ((p.lat - frame.lat) * M_PER_DEG_LAT) / frame.mpu,
    };
}

function unproject(frame: Frame, x: number, y: number): Point {
    const cos = Math.cos((frame.lat * Math.PI) / 180);
    return {
        lat: frame.lat + ((H / 2 - y) * frame.mpu) / M_PER_DEG_LAT,
        lng: frame.lng + ((x - W / 2) * frame.mpu) / (M_PER_DEG_LAT * cos),
    };
}

function scaleBar(mpu: number) {
    const steps = [10, 20, 50, 100, 200, 500, 1000, 2000, 5000, 10000, 20000];
    const metres = steps.find((s) => s / mpu >= 50) ?? 20000;
    return { metres, width: metres / mpu, label: metres >= 1000 ? `${metres / 1000} km` : `${metres} m` };
}

function MangkalPin({
    x,
    y,
    label,
    faded,
    size = 30,
}: {
    x: number;
    y: number;
    label?: string;
    faded?: boolean;
    size?: number;
}) {
    const h = size * 1.2;
    return (
        <g transform={`translate(${x - size / 2} ${y - h})`} opacity={faded ? 0.5 : 1}>
            <svg width={size} height={h} viewBox="0 0 40 48" overflow="visible">
                <path
                    d="M20 46s-15-13-15-26a15 15 0 0 1 30 0c0 13-15 26-15 26z"
                    className="fill-secondary stroke-white"
                    strokeWidth="3"
                />
                {label ? (
                    <text x="20" y="25" textAnchor="middle" className="fill-white" fontSize="16" fontWeight="800">
                        {label}
                    </text>
                ) : (
                    <circle cx="20" cy="19" r="5" className="fill-white" />
                )}
            </svg>
        </g>
    );
}

function KelilingPin({ x, y }: { x: number; y: number }) {
    return (
        <g>
            <circle cx={x} cy={y} r="19" className="fill-primary" opacity="0.18" />
            <circle cx={x} cy={y} r="12" className="fill-primary stroke-white" strokeWidth="3" />
        </g>
    );
}

export default function PointMap({ pins, circles = [], picked, onPick, onPinClick, ariaLabel, hint }: Props) {
    const svgRef = useRef<SVGSVGElement>(null);
    const dragging = useRef(false);
    const [frameKey, setFrameKey] = useState(0);

    const framePoints = useMemo(
        () => [...pins, ...(picked ? [picked] : []), ...circles],
        // The frame follows typed/pasted points, not every pixel of a drag.
        // eslint-disable-next-line react-hooks/exhaustive-deps
        [pins, circles, frameKey, picked === null || picked === undefined],
    );
    const frame = useMemo(() => frameOf(framePoints), [framePoints]);

    // A picked point that leaves the frame (pasted far away) re-frames the map.
    useEffect(() => {
        if (!frame || !picked || dragging.current) return;
        const p = project(frame, picked);
        if (p.x < 12 || p.x > W - 12 || p.y < 24 || p.y > H - 8) setFrameKey((k) => k + 1);
    }, [frame, picked]);

    const toPoint = (event: PointerEvent<SVGSVGElement>): Point | null => {
        const svg = svgRef.current;
        if (!svg || !frame) return null;
        const rect = svg.getBoundingClientRect();
        const x = ((event.clientX - rect.left) / rect.width) * W;
        const y = ((event.clientY - rect.top) / rect.height) * H;
        return unproject(frame, x, y);
    };

    const nudge = (event: KeyboardEvent<SVGGElement>) => {
        if (!picked || !onPick || !frame) return;
        const step = frame.mpu * 4;
        const dLat = step / M_PER_DEG_LAT;
        const dLng = step / (M_PER_DEG_LAT * Math.cos((picked.lat * Math.PI) / 180));
        const moves: Record<string, Point> = {
            ArrowUp: { lat: picked.lat + dLat, lng: picked.lng },
            ArrowDown: { lat: picked.lat - dLat, lng: picked.lng },
            ArrowLeft: { lat: picked.lat, lng: picked.lng - dLng },
            ArrowRight: { lat: picked.lat, lng: picked.lng + dLng },
        };
        const next = moves[event.key];
        if (next) {
            event.preventDefault();
            onPick(next);
        }
    };

    if (!frame) {
        return (
            <div className="grid aspect-[5/3] w-full place-items-center rounded-lg bg-map-bg p-6 text-center text-sm font-semibold text-muted">
                {onPick
                    ? 'Tempel koordinat atau tautan Google Maps di bawah. Titiknya lalu tampil di sini dan bisa digeser.'
                    : 'Belum ada titik.'}
            </div>
        );
    }

    const bar = scaleBar(frame.mpu);
    const gridStep = bar.width;

    return (
        <div className="relative overflow-hidden rounded-lg bg-map-bg">
            <svg
                ref={svgRef}
                viewBox={`0 0 ${W} ${H}`}
                role="img"
                aria-label={ariaLabel}
                className={`block h-auto w-full touch-none ${onPick ? 'cursor-crosshair' : ''}`}
                onPointerDown={(event) => {
                    if (!onPick) return;
                    const point = toPoint(event);
                    if (!point) return;
                    dragging.current = true;
                    event.currentTarget.setPointerCapture(event.pointerId);
                    onPick(point);
                }}
                onPointerMove={(event) => {
                    if (!dragging.current || !onPick) return;
                    const point = toPoint(event);
                    if (point) onPick(point);
                }}
                onPointerUp={() => {
                    dragging.current = false;
                }}
            >
                <rect width={W} height={H} className="fill-map-bg" />
                <g className="stroke-map-edge" strokeWidth="1">
                    {Array.from({ length: Math.ceil(W / gridStep) + 1 }, (_, i) => (
                        <line
                            key={`v${i}`}
                            x1={W / 2 + (i - Math.ceil(W / gridStep / 2)) * gridStep}
                            y1="0"
                            x2={W / 2 + (i - Math.ceil(W / gridStep / 2)) * gridStep}
                            y2={H}
                        />
                    ))}
                    {Array.from({ length: Math.ceil(H / gridStep) + 1 }, (_, i) => (
                        <line
                            key={`h${i}`}
                            x1="0"
                            y1={H / 2 + (i - Math.ceil(H / gridStep / 2)) * gridStep}
                            x2={W}
                            y2={H / 2 + (i - Math.ceil(H / gridStep / 2)) * gridStep}
                        />
                    ))}
                </g>
                {circles.map((circle, index) => {
                    const c = project(frame, circle);
                    return (
                        <circle
                            key={`c${index}`}
                            cx={c.x}
                            cy={c.y}
                            r={Math.max(6, circle.radiusM / frame.mpu)}
                            className="fill-primary/10 stroke-primary"
                            strokeDasharray="4 4"
                        />
                    );
                })}
                {pins.map((pin) => {
                    const p = project(frame, pin);
                    const body =
                        pin.kind === 'keliling' ? (
                            <KelilingPin x={p.x} y={p.y} />
                        ) : (
                            <MangkalPin x={p.x} y={p.y} label={pin.label} faded={pin.faded} />
                        );
                    return onPinClick ? (
                        <g
                            key={pin.id}
                            role="button"
                            tabIndex={0}
                            aria-label={pin.title ?? `Tempat ${pin.label ?? ''}`}
                            className="cursor-pointer focus:outline-none"
                            onPointerDown={(event) => event.stopPropagation()}
                            onClick={() => onPinClick(pin.id)}
                            onKeyDown={(event) => {
                                if (event.key === 'Enter' || event.key === ' ') {
                                    event.preventDefault();
                                    onPinClick(pin.id);
                                }
                            }}
                        >
                            {pin.title && <title>{pin.title}</title>}
                            {body}
                        </g>
                    ) : (
                        <g key={pin.id}>
                            {pin.title && <title>{pin.title}</title>}
                            {body}
                        </g>
                    );
                })}
                {picked && (
                    <g
                        tabIndex={onPick ? 0 : undefined}
                        role={onPick ? 'slider' : undefined}
                        aria-label={onPick ? 'Titik tempat. Geser dengan tombol panah.' : undefined}
                        aria-valuetext={onPick ? `${picked.lat.toFixed(5)}, ${picked.lng.toFixed(5)}` : undefined}
                        onKeyDown={nudge}
                        className="focus:outline-none"
                    >
                        <MangkalPin {...project(frame, picked)} size={36} />
                    </g>
                )}
                <g transform={`translate(${W - bar.width - 14} ${H - 14})`}>
                    <rect x="-6" y="-16" width={bar.width + 12} height="22" rx="6" className="fill-white/85" />
                    <line x1="0" y1="0" x2={bar.width} y2="0" className="stroke-ink" strokeWidth="2" />
                    <text
                        x={bar.width / 2}
                        y="-5"
                        textAnchor="middle"
                        className="fill-ink"
                        fontSize="10"
                        fontWeight="700"
                    >
                        {bar.label}
                    </text>
                </g>
            </svg>
            {hint && (
                <span className="pointer-events-none absolute bottom-2.5 left-2.5 rounded-sm bg-white/90 px-2.5 py-1.5 text-[12.5px] font-bold shadow-card">
                    {hint}
                </span>
            )}
        </div>
    );
}
