import Icon from '@/components/Icon';

export default function FieldError({ message, id }: { message?: string; id?: string }) {
    if (!message) return null;
    return (
        <div className="msg err" id={id} role="alert">
            <Icon name="alert" size="xs" />
            {message}
        </div>
    );
}
