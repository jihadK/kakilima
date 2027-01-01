import { useForm } from '@inertiajs/react';
import { useEffect, useId, useMemo, useRef, useState } from 'react';

import FieldError from '@/components/FieldError';
import Icon from '@/components/Icon';
import ConfirmDialog from '@/components/lapak/ConfirmDialog';
import Drawer from '@/components/lapak/Drawer';
import PointMap, { type MapPin } from '@/components/lapak/PointMap';
import { CONFLICT_MESSAGE } from '@/components/lapak/ProductPanel';
import { compressPhoto } from '@/lib/image';
import {
    clock,
    coordText,
    crossesMidnight,
    DAYS,
    dayLong,
    distanceM,
    mapsLink,
    nightLabel,
    normalizeTime,
    parseCoordinates,
    photoProblem,
    rangesOverlap,
    weekRanges,
    type Point,
} from '@/lib/lapak';
import { showToast } from '@/lib/toast';
import type { AreaGuess, AreaHit, LapakHeader, Spot } from '@/types/lapak';

interface Row {
    key: number;
    days: number[];
    start: string;
    end: string;
}

interface Fields {
    _method?: 'patch';
    name: string;
    landmark: string;
    address: string;
    is_primary: boolean;
    updated_at?: string;
}

interface Props {
    seller: LapakHeader;
    spot: Spot | null;
    spots: Spot[];
    radiusM: number;
    maxSpots: number;
    onClose: () => void;
    onOpenSpot: (spot: Spot) => void;
    onDelete: (spot: Spot) => void;
    onReload: () => void;
}

const PRESETS = [
    { label: 'Setiap hari', days: [1, 2, 3, 4, 5, 6, 7] },
    { label: 'Sen–Jum', days: [1, 2, 3, 4, 5] },
    { label: 'Sab–Min', days: [6, 7] },
];

async function getJson<T>(url: string): Promise<T | null> {
    try {
        const response = await fetch(url, {
            headers: { Accept: 'application/json', 'X-Requested-With': 'XMLHttpRequest' },
            credentials: 'same-origin',
        });
        return response.ok ? ((await response.json()) as T) : null;
    } catch {
        return null;
    }
}

/** Panel Tambah / Ubah tempat (640 px): titik, daerah, nama, patokan, alamat, foto, jadwal. */
export default function SpotPanel({
    seller,
    spot,
    spots,
    radiusM,
    maxSpots,
    onClose,
    onOpenSpot,
    onDelete,
    onReload,
}: Props) {
    const uid = useId();
    const coordRef = useRef<HTMLInputElement>(null);
    const photoRef = useRef<HTMLInputElement>(null);
    const rowKey = useRef(0);
    const nextKey = () => {
        rowKey.current += 1;
        return rowKey.current;
    };

    const form = useForm<Fields>(
        spot
            ? {
                  _method: 'patch',
                  name: spot.name,
                  landmark: spot.landmark ?? '',
                  address: spot.address ?? '',
                  is_primary: spot.is_primary,
                  updated_at: spot.updated_at,
              }
            : { name: '', landmark: '', address: '', is_primary: spots.length === 0 },
    );
    const { data, setData, processing } = form;
    const errors = form.errors as Record<string, string | undefined>;

    const initialPoint = spot ? { lat: spot.lat, lng: spot.lng } : null;
    const [point, setPoint] = useState<Point | null>(initialPoint);
    const [coord, setCoord] = useState(initialPoint ? coordText(initialPoint) : '');
    const [coordError, setCoordError] = useState<string | null>(null);

    const [area, setArea] = useState<{ code: string; label: string } | null>(
        spot?.area_code ? { code: spot.area_code, label: spot.area_label ?? spot.area_code } : null,
    );
    const [customArea, setCustomArea] = useState(spot?.custom_area_name ?? '');
    const [areaQuery, setAreaQuery] = useState(spot?.custom_area_name ?? spot?.area_label ?? '');
    const [areaHits, setAreaHits] = useState<AreaHit[] | null>(null);
    const [areaManual, setAreaManual] = useState(Boolean(spot));
    const [automaticName, setAutomaticName] = useState<string | null>(null);

    const initialRows: Row[] = (spot?.schedules ?? []).map((group) => ({
        key: nextKey(),
        days: [...group.days],
        start: clock(group.start),
        end: clock(group.end),
    }));
    const [rows, setRows] = useState<Row[]>(initialRows);
    const [focusedRow, setFocusedRow] = useState<number | null>(null);
    const [timeErrors, setTimeErrors] = useState<Record<string, string>>({});

    const [photo, setPhoto] = useState<File | null>(null);
    const [photoPreview, setPhotoPreview] = useState<string | null>(null);
    const [photoError, setPhotoError] = useState<string | null>(null);
    const [removePhoto, setRemovePhoto] = useState(false);

    const [nearDismissed, setNearDismissed] = useState(false);
    const [confirmDiscard, setConfirmDiscard] = useState(false);

    const others = useMemo(() => spots.filter((s) => s.id !== spot?.id), [spots, spot]);
    const near = useMemo(() => {
        if (!point) return null;
        let best: { spot: Spot; m: number } | null = null;
        for (const other of others) {
            const m = distanceM(point, other);
            if (m <= radiusM && (!best || m < best.m)) best = { spot: other, m };
        }
        return best;
    }, [point, others, radiusM]);

    useEffect(
        () => () => {
            if (photoPreview) URL.revokeObjectURL(photoPreview);
        },
        [photoPreview],
    );

    // Daerah otomatis dari titik (kelurahan terdekat, KPT-148) selama Admin belum memilih sendiri.
    useEffect(() => {
        if (!point) return;
        const timer = window.setTimeout(async () => {
            const result = await getJson<{ data: AreaGuess | null }>(
                `/admin/areas/nearest?lat=${point.lat.toFixed(7)}&lng=${point.lng.toFixed(7)}`,
            );
            const guess = result?.data ?? null;
            setAutomaticName(guess?.automatic_name ?? null);
            if (guess && !areaManual) {
                setArea({ code: guess.area_code, label: guess.area_name });
                setAreaQuery(guess.area_name);
                setCustomArea('');
            }
        }, 400);
        return () => window.clearTimeout(timer);
    }, [point, areaManual]);

    useEffect(() => {
        const q = areaQuery.trim();
        if (!areaManual || q.length < 3 || q === area?.label || q === customArea) {
            setAreaHits(null);
            return;
        }
        const timer = window.setTimeout(async () => {
            const result = await getJson<{ data: AreaHit[] }>(`/admin/areas?q=${encodeURIComponent(q)}&limit=8`);
            setAreaHits(result?.data ?? []);
        }, 300);
        return () => window.clearTimeout(timer);
    }, [areaQuery, areaManual, area, customArea]);

    const snapshot = JSON.stringify([point, area, customArea, rows.map((r) => [r.days, r.start, r.end])]);
    const initialSnapshot = useRef(snapshot);
    const dirty = form.isDirty || snapshot !== initialSnapshot.current || photo !== null || removePhoto;
    const conflict = Boolean(errors.updated_at);

    const applyCoordText = (text: string) => {
        setCoord(text);
        if (text.trim() === '') {
            setCoordError(null);
            return;
        }
        const parsed = parseCoordinates(text);
        if (parsed) {
            setPoint(parsed);
            setCoordError(null);
            setNearDismissed(false);
        } else {
            setCoordError('Koordinat tidak dikenali. Contoh: -7,7712, 110,3778.');
        }
    };

    const pick = (next: Point) => {
        setPoint(next);
        setCoord(coordText(next));
        setCoordError(null);
        setNearDismissed(false);
    };

    const updateRow = (key: number, patch: Partial<Row>) =>
        setRows((current) => current.map((row) => (row.key === key ? { ...row, ...patch } : row)));

    const applyPreset = (days: number[]) => {
        const target = rows.find((row) => row.key === focusedRow);
        if (target) {
            updateRow(target.key, { days });
        } else {
            const key = nextKey();
            setRows((current) => [...current, { key, days, start: '', end: '' }]);
            setFocusedRow(key);
        }
    };

    const blurTime = (row: Row, field: 'start' | 'end') => {
        const value = row[field];
        const id = `${row.key}-${field}`;
        if (value.trim() === '') return;
        const normal = normalizeTime(value);
        if (normal) {
            updateRow(row.key, { [field]: normal });
            setTimeErrors((current) => {
                const rest = { ...current };
                delete rest[id];
                return rest;
            });
        } else {
            setTimeErrors((current) => ({ ...current, [id]: 'Jam tidak valid. Contoh: 16.00.' }));
        }
    };

    const overlapWarning = (row: Row): string | null => {
        const start = normalizeTime(row.start);
        const end = normalizeTime(row.end);
        if (!start || !end || start === end || row.days.length === 0) return null;
        for (const day of row.days) {
            const mine = weekRanges([day], start, end);
            for (const other of others) {
                for (const group of other.schedules) {
                    if (rangesOverlap(mine, weekRanges(group.days, clock(group.start), clock(group.end)))) {
                        return `${dayLong(day)} ${start}–${end} bertumpuk dengan jadwal di "${other.name}". Tetap boleh disimpan.`;
                    }
                }
            }
        }
        return null;
    };

    const choosePhoto = async (file: File | undefined) => {
        if (!file) return;
        const problem = photoProblem(file);
        if (problem) {
            setPhotoError(problem);
            return;
        }
        setPhotoError(null);
        const small = await compressPhoto(file);
        setPhoto(small);
        setPhotoPreview(URL.createObjectURL(small));
        setRemovePhoto(false);
    };

    const submit = () => {
        if (conflict) return;
        const url = spot ? `/admin/sellers/${seller.id}/spots/${spot.id}` : `/admin/sellers/${seller.id}/spots`;
        form.transform((fields) => {
            const out: Record<string, unknown> = {
                ...fields,
                area_code: area && !customArea ? area.code : '',
                custom_area_name: customArea,
                schedules: rows.map((row) => ({
                    days: [...row.days].sort((a, b) => a - b),
                    start: normalizeTime(row.start) ?? row.start,
                    end: normalizeTime(row.end) ?? row.end,
                })),
                remove_photo: removePhoto,
            };
            if (point) {
                out.lat = point.lat.toFixed(7);
                out.lng = point.lng.toFixed(7);
            }
            if (photo) out.photo = photo;
            return out as unknown as Fields;
        });
        form.post(url, {
            forceFormData: true,
            preserveScroll: true,
            preserveState: true,
            onSuccess: (page) => {
                if (!page.flash.problem) onClose();
            },
            onNetworkError: () =>
                showToast({ kind: 'error', message: 'Belum tersimpan. Periksa koneksi lalu coba lagi.' }),
        });
    };

    const scheduleErrors = Object.keys(errors).filter((key) => key.startsWith('schedules'));
    const otherErrors = Object.keys(errors).filter((key) => !key.startsWith('schedules') && key !== 'updated_at');
    const rowError = (index: number, field: string) => errors[`schedules.${index}.${field}`];

    const mapPins: MapPin[] = others.map((other, index) => ({
        id: other.id,
        lat: other.lat,
        lng: other.lng,
        kind: 'mangkal',
        faded: true,
        label: String(spots.indexOf(other) + 1 || index + 1),
        title: other.name,
    }));

    const requestClose = () => (dirty && !processing ? setConfirmDiscard(true) : onClose());

    return (
        <>
            <Drawer
                open
                wide
                title={spot ? 'Ubah tempat' : 'Tambah tempat'}
                sub={spot ? spot.name : `${seller.business_name} · ${spots.length} dari ${maxSpots}`}
                onClose={requestClose}
                initialFocus={coordRef}
                footer={
                    <>
                        {spot ? (
                            <button type="button" className="btn-link danger mr-auto" onClick={() => onDelete(spot)}>
                                Hapus tempat
                            </button>
                        ) : (
                            <span className="mr-auto" />
                        )}
                        <button type="button" className="btn btn-ghost" onClick={requestClose}>
                            Batal
                        </button>
                        <button
                            type="button"
                            className="btn btn-primary"
                            disabled={processing || conflict}
                            onClick={submit}
                        >
                            {processing ? <span className="spin" /> : <Icon name="check" size="sm" />}
                            Simpan Tempat
                        </button>
                    </>
                }
            >
                {conflict && (
                    <div className="banner danger" role="alert">
                        <Icon name="alert" />
                        <div className="min-w-0 flex-1">
                            <b>{CONFLICT_MESSAGE}</b>
                            Tempat ini baru saja diubah. Isian Anda belum disimpan.
                        </div>
                        <button type="button" className="btn btn-ghost btn-sm self-center" onClick={onReload}>
                            <Icon name="refresh" size="sm" />
                            Muat data terbaru
                        </button>
                    </div>
                )}
                {near && !nearDismissed && (
                    <div className="banner warn" role="status">
                        <Icon name="alert" />
                        <div className="min-w-0 flex-1">
                            <b>
                                Titik ini {Math.round(near.m)} m dari "{near.spot.name}"
                            </b>
                            Kemungkinan tempat yang sama. Pakai tempat itu saja agar jadwal tidak terpecah.
                        </div>
                        <div className="flex flex-wrap items-center gap-2 self-center">
                            <button
                                type="button"
                                className="btn btn-ghost btn-sm"
                                onClick={() => onOpenSpot(near.spot)}
                            >
                                Buka {near.spot.name}
                            </button>
                            <button type="button" className="btn-link" onClick={() => setNearDismissed(true)}>
                                Tetap tempat baru
                            </button>
                        </div>
                    </div>
                )}
                {(scheduleErrors.length > 0 || otherErrors.length > 0) && !conflict && (
                    <div className="banner danger" role="alert">
                        <Icon name="alert" />
                        <div>
                            <b>
                                {errors.limit ??
                                    (scheduleErrors.length > 0 && otherErrors.length === 0
                                        ? 'Jadwal belum bisa disimpan'
                                        : `Periksa ${scheduleErrors.length + otherErrors.length} isian yang ditandai merah`)}
                            </b>
                            Perbaiki isian yang ditandai merah.
                        </div>
                    </div>
                )}

                <div>
                    <span className="field-label">
                        Titik di peta <span className="text-danger">*</span>
                    </span>
                    <PointMap
                        pins={mapPins}
                        circles={near && !nearDismissed ? [{ lat: near.spot.lat, lng: near.spot.lng, radiusM }] : []}
                        picked={point}
                        onPick={pick}
                        ariaLabel="Pilih titik tempat"
                        hint={point ? 'Klik peta atau geser pin untuk memindahkan titik' : undefined}
                    />
                    <div className="mt-2.5 grid gap-2.5 tablet:grid-cols-2">
                        <div>
                            <label className="sr-only" htmlFor={`${uid}-coord`}>
                                Koordinat
                            </label>
                            <input
                                ref={coordRef}
                                id={`${uid}-coord`}
                                className={`inp ${coordError || errors.lat || errors.lng ? 'err' : ''}`}
                                value={coord}
                                placeholder="-7,7712, 110,3778"
                                aria-invalid={coordError || errors.lat ? true : undefined}
                                aria-describedby={`${uid}-coord-hint`}
                                onChange={(event) => applyCoordText(event.target.value)}
                            />
                            <FieldError message={coordError ?? errors.lat ?? errors.lng} />
                            <div className="hint" id={`${uid}-coord-hint`}>
                                Boleh tempel koordinat atau tautan Google Maps.{' '}
                                {point && (
                                    <a
                                        href={mapsLink(point)}
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        className="font-bold text-primary-hover"
                                    >
                                        Cek di Google Maps ↗
                                    </a>
                                )}
                            </div>
                        </div>
                        <div className="relative">
                            <label className="sr-only" htmlFor={`${uid}-area`}>
                                Daerah
                            </label>
                            <input
                                id={`${uid}-area`}
                                className={`inp ${errors.area_code || errors.custom_area_name ? 'err' : ''}`}
                                value={areaQuery}
                                placeholder="Daerah (kelurahan)"
                                role="combobox"
                                aria-expanded={areaHits !== null}
                                aria-controls={`${uid}-area-list`}
                                aria-autocomplete="list"
                                onChange={(event) => {
                                    setAreaManual(true);
                                    setAreaQuery(event.target.value);
                                }}
                            />
                            {areaHits !== null && (
                                <ul
                                    id={`${uid}-area-list`}
                                    role="listbox"
                                    className="absolute top-12 right-0 left-0 z-10 m-0 max-h-60 list-none overflow-y-auto rounded-input border border-line bg-white p-1 shadow-float"
                                >
                                    {areaHits.map((hit) => (
                                        <li key={hit.code}>
                                            <button
                                                type="button"
                                                role="option"
                                                aria-selected={area?.code === hit.code}
                                                className="block w-full cursor-pointer rounded-sm border-0 bg-transparent px-2.5 py-2 text-left text-sm hover:bg-surface-2"
                                                onClick={() => {
                                                    setArea({ code: hit.code, label: hit.label });
                                                    setAreaQuery(hit.label);
                                                    setCustomArea('');
                                                    setAreaHits(null);
                                                }}
                                            >
                                                {hit.label}
                                            </button>
                                        </li>
                                    ))}
                                    {areaHits.length === 0 && (
                                        <li>
                                            <button
                                                type="button"
                                                role="option"
                                                aria-selected={false}
                                                className="block w-full cursor-pointer rounded-sm border-0 bg-transparent px-2.5 py-2 text-left text-sm hover:bg-surface-2"
                                                onClick={() => {
                                                    setCustomArea(areaQuery.trim());
                                                    setArea(null);
                                                    setAreaHits(null);
                                                }}
                                            >
                                                Tidak ditemukan. Pakai "<b>{areaQuery.trim()}</b>" sebagai nama daerah
                                            </button>
                                        </li>
                                    )}
                                </ul>
                            )}
                            <FieldError message={errors.area_code ?? errors.custom_area_name} />
                            <div className="hint">
                                {customArea
                                    ? 'Nama daerah diketik sendiri.'
                                    : 'Daerah terisi otomatis dari titik; bisa dipilih ulang.'}
                            </div>
                        </div>
                    </div>
                </div>

                <div className="grid gap-[18px] tablet:grid-cols-2">
                    <div>
                        <label className="field-label" htmlFor={`${uid}-name`}>
                            Nama tempat <span className="font-medium text-muted">(boleh kosong)</span>
                        </label>
                        <input
                            id={`${uid}-name`}
                            className={`inp ${errors.name ? 'err' : ''}`}
                            value={data.name}
                            maxLength={60}
                            placeholder={automaticName ? `Otomatis: ${automaticName}` : 'Otomatis dari daerah terdekat'}
                            onChange={(event) => setData('name', event.target.value)}
                        />
                        <FieldError message={errors.name} />
                        {!spot && <div className="hint">Kosong = nama otomatis dari daerah terdekat.</div>}
                    </div>
                    <div>
                        <label className="field-label" htmlFor={`${uid}-landmark`}>
                            Patokan <span className="font-medium text-muted">(boleh kosong)</span>
                        </label>
                        <input
                            id={`${uid}-landmark`}
                            className={`inp ${errors.landmark ? 'err' : ''}`}
                            value={data.landmark}
                            maxLength={120}
                            placeholder="mis. sebelah warung Bu Ani"
                            onChange={(event) => setData('landmark', event.target.value)}
                        />
                        <FieldError message={errors.landmark} />
                    </div>
                    <div className="tablet:col-span-2">
                        <label className="field-label" htmlFor={`${uid}-address`}>
                            Alamat <span className="font-medium text-muted">(boleh kosong)</span>
                        </label>
                        <input
                            id={`${uid}-address`}
                            className={`inp ${errors.address ? 'err' : ''}`}
                            value={data.address}
                            maxLength={160}
                            onChange={(event) => setData('address', event.target.value)}
                        />
                        <FieldError message={errors.address} />
                    </div>
                    <div className="tablet:col-span-2">
                        <span className="field-label">
                            Foto tempat <span className="font-medium text-muted">(boleh kosong)</span>
                        </span>
                        <div className="flex flex-wrap items-center gap-3.5 rounded-md border-[1.5px] border-dashed border-line-strong bg-surface-2 p-3.5">
                            <span className="grid h-[72px] w-24 shrink-0 place-items-center overflow-hidden rounded-sm bg-white text-muted">
                                {photoPreview ? (
                                    <img src={photoPreview} alt="" className="size-full object-cover" />
                                ) : spot?.photo_thumb_url && !removePhoto ? (
                                    <img src={spot.photo_thumb_url} alt="" className="size-full object-cover" />
                                ) : (
                                    <Icon name="camera" />
                                )}
                            </span>
                            <div className="min-w-40 flex-1 text-sm">
                                <b className="block">Seret foto ke sini atau pilih file</b>
                                Membantu pembeli mengenali tempat. JPG/PNG/WEBP ≤ 5 MB.
                            </div>
                            <div className="flex flex-col items-end gap-1">
                                <button
                                    type="button"
                                    className="btn btn-ghost btn-sm"
                                    onClick={() => photoRef.current?.click()}
                                >
                                    {photo || (spot?.photo_thumb_url && !removePhoto) ? 'Ganti File' : 'Pilih File'}
                                </button>
                                {(photo || (spot?.photo_thumb_url && !removePhoto)) && (
                                    <button
                                        type="button"
                                        className="btn-link danger"
                                        onClick={() => {
                                            setPhoto(null);
                                            setPhotoPreview(null);
                                            if (spot?.photo_thumb_url) setRemovePhoto(true);
                                        }}
                                    >
                                        Hapus foto
                                    </button>
                                )}
                            </div>
                            <input
                                ref={photoRef}
                                type="file"
                                accept="image/jpeg,image/png,image/webp"
                                className="sr-only"
                                tabIndex={-1}
                                aria-hidden="true"
                                onChange={(event) => {
                                    void choosePhoto(event.target.files?.[0]);
                                    event.target.value = '';
                                }}
                            />
                        </div>
                        <FieldError message={photoError ?? errors.photo} />
                    </div>
                </div>

                <div>
                    <span className="field-label">
                        Jadwal <span className="font-medium text-muted">(boleh kosong = "Jadwal tidak tetap")</span>
                    </span>
                    <div className="flex flex-col gap-2.5">
                        {rows.map((row, index) => {
                            const start = normalizeTime(row.start);
                            const end = normalizeTime(row.end);
                            const night = start && end && start !== end && crossesMidnight(start, end);
                            const daysError = rowError(index, 'days');
                            const startError = rowError(index, 'start') ?? timeErrors[`${row.key}-start`];
                            const endError = rowError(index, 'end') ?? timeErrors[`${row.key}-end`];
                            const sameTime =
                                start && end && start === end ? 'Jam mulai dan jam selesai tidak boleh sama.' : null;
                            const bad = Boolean(daysError || startError || endError);
                            const warning = overlapWarning(row);
                            return (
                                <fieldset
                                    key={row.key}
                                    className={`m-0 flex flex-col gap-2.5 rounded-md border-[1.5px] px-3.5 py-3 ${bad ? 'border-danger bg-danger-wash' : 'border-line bg-surface-2'}`}
                                    onFocus={() => setFocusedRow(row.key)}
                                >
                                    <legend className="sr-only">Baris jadwal {index + 1}</legend>
                                    <div className="flex flex-wrap items-center gap-2">
                                        <span className="w-10 text-cap font-bold text-muted">Hari</span>
                                        <div className="flex flex-wrap gap-1">
                                            {DAYS.map((day) => (
                                                <button
                                                    key={day.n}
                                                    type="button"
                                                    className="dchip"
                                                    aria-pressed={row.days.includes(day.n)}
                                                    aria-label={day.long}
                                                    onClick={() =>
                                                        updateRow(row.key, {
                                                            days: row.days.includes(day.n)
                                                                ? row.days.filter((d) => d !== day.n)
                                                                : [...row.days, day.n],
                                                        })
                                                    }
                                                >
                                                    {day.short}
                                                </button>
                                            ))}
                                        </div>
                                    </div>
                                    <FieldError message={daysError} />
                                    <div className="flex flex-wrap items-center gap-2">
                                        <span className="w-10 text-cap font-bold text-muted">Jam</span>
                                        <input
                                            className={`inp time ${startError ? 'err' : ''}`}
                                            value={row.start}
                                            inputMode="numeric"
                                            placeholder="06.00"
                                            aria-label={`Jam mulai baris ${index + 1}`}
                                            aria-invalid={startError ? true : undefined}
                                            onChange={(event) => updateRow(row.key, { start: event.target.value })}
                                            onBlur={() => blurTime(row, 'start')}
                                        />
                                        <span className="text-sm text-muted">sampai</span>
                                        <input
                                            className={`inp time ${endError ? 'err' : ''}`}
                                            value={row.end}
                                            inputMode="numeric"
                                            placeholder="10.00"
                                            aria-label={`Jam selesai baris ${index + 1}`}
                                            aria-invalid={endError ? true : undefined}
                                            onChange={(event) => updateRow(row.key, { end: event.target.value })}
                                            onBlur={() => blurTime(row, 'end')}
                                        />
                                        {night && end && (
                                            <span className="night">
                                                <Icon name="moon" size="xs" />
                                                Lewat tengah malam · {nightLabel(row.days, end)}
                                            </span>
                                        )}
                                        <button
                                            type="button"
                                            className="btn-icon ml-auto"
                                            aria-label={`Hapus baris jadwal ${index + 1}`}
                                            onClick={() => setRows(rows.filter((r) => r.key !== row.key))}
                                        >
                                            <Icon name="trash" size="sm" />
                                        </button>
                                    </div>
                                    <FieldError message={startError ?? endError ?? sameTime ?? undefined} />
                                    {warning && !bad && (
                                        <div className="msg warn">
                                            <Icon name="info" size="xs" />
                                            {warning}
                                        </div>
                                    )}
                                </fieldset>
                            );
                        })}
                        <FieldError message={errors.schedules} />
                        <div className="flex flex-wrap items-center gap-1.5 text-cap font-semibold text-muted">
                            <button
                                type="button"
                                className="btn btn-ghost btn-sm"
                                onClick={() => {
                                    const key = nextKey();
                                    setRows([...rows, { key, days: [], start: '', end: '' }]);
                                    setFocusedRow(key);
                                }}
                            >
                                <Icon name="plus" size="sm" />
                                Tambah baris jadwal
                            </button>
                            Cepat:
                            {PRESETS.map((preset) => (
                                <button
                                    key={preset.label}
                                    type="button"
                                    className="uchip"
                                    onMouseDown={(event) => event.preventDefault()}
                                    onClick={() => applyPreset(preset.days)}
                                >
                                    {preset.label}
                                </button>
                            ))}
                        </div>
                        <div className="hint mt-0">
                            Ketik jam seperti <b>1600</b> atau <b>16.00</b>. Jam selesai lebih kecil dari jam mulai
                            berarti selesai keesokan hari. Mengubah jadwal tidak mengubah sesi yang sedang berjalan.
                        </div>
                    </div>
                </div>

                <label className="inline-flex min-h-9 cursor-pointer items-center gap-2.5 text-sm font-bold">
                    <input
                        type="checkbox"
                        className="size-5 accent-primary"
                        checked={data.is_primary}
                        onChange={(event) => setData('is_primary', event.target.checked)}
                    />
                    Jadikan tempat utama
                </label>
            </Drawer>
            <ConfirmDialog
                open={confirmDiscard}
                title="Buang perubahan?"
                confirmLabel="Buang"
                cancelLabel="Lanjut mengisi"
                onClose={() => setConfirmDiscard(false)}
                onConfirm={() => {
                    setConfirmDiscard(false);
                    onClose();
                }}
            >
                Isian tempat dan jadwal yang belum disimpan akan hilang.
            </ConfirmDialog>
        </>
    );
}
