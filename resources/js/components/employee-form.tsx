import { Form, Link } from '@inertiajs/react';

import DatePicker from '@/components/date-picker';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';

interface Props {
    action: string;
    method: 'post' | 'put';
    cancel: string;
    submitLabel: string;
    validSince: string;
    /** The earliest date a version may start on, `YYYY-MM-DD`. */
    minValidSince?: string;
    validSinceHint: string;
    employee?: { name: string; position: string; salary: number };
}

export default function EmployeeForm({
    action,
    method,
    cancel,
    submitLabel,
    validSince,
    minValidSince,
    validSinceHint,
    employee,
}: Props) {
    return (
        <Form action={action} method={method} className="flex max-w-xl flex-col gap-6">
            {({ errors, processing }) => (
                <>
                    <Field id="valid_since" label="In effect from" error={errors.valid_since} hint={validSinceHint}>
                        <DatePicker
                            id="valid_since"
                            name="valid_since"
                            defaultValue={validSince}
                            min={minValidSince}
                            invalid={!!errors.valid_since}
                        />
                    </Field>
                    <Field id="name" label="Name" error={errors.name}>
                        <Input id="name" name="name" defaultValue={employee?.name} maxLength={255} required autoFocus />
                    </Field>
                    <Field id="position" label="Position" error={errors.position}>
                        <Input
                            id="position"
                            name="position"
                            defaultValue={employee?.position}
                            maxLength={255}
                            required
                        />
                    </Field>
                    <Field id="salary" label="Salary" error={errors.salary}>
                        <Input
                            id="salary"
                            name="salary"
                            type="number"
                            min={0}
                            defaultValue={employee?.salary}
                            required
                        />
                    </Field>

                    <div className="flex gap-2">
                        <Button type="submit" disabled={processing}>
                            {submitLabel}
                        </Button>
                        <Button variant="ghost" asChild>
                            <Link href={cancel}>Cancel</Link>
                        </Button>
                    </div>
                </>
            )}
        </Form>
    );
}

function Field({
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
