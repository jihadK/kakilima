import { statusColors, statusLabels } from '@/lib/format';
import type { VerificationStatus } from '@/types';

export default function StatusChip({ status }: { status: VerificationStatus }) {
    return <span className={`chip ${statusColors[status]}`}>{statusLabels[status]}</span>;
}
