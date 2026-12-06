import { Label } from '@/components/ui/label';

/** A labelled form control with its validation error, or a hint when there's none. */
export default function Field({
    id,
    label,
    error,
    hint,
    children,
}: {
    id: string;
    label: string;
    error?: string;
    hint?: string;
    children: React.ReactNode;
}) {
    return (
        <div className="flex flex-col gap-2">
            <Label htmlFor={id}>{label}</Label>
            {children}
            {error ? (
                <span className="text-sm text-destructive">{error}</span>
            ) : (
                hint && <span className="text-sm text-muted-foreground">{hint}</span>
            )}
        </div>
    );
}
