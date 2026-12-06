import { Form, Link } from '@inertiajs/react';

import DatePicker from '@/components/date-picker';
import Field from '@/components/form-field';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';

interface Props {
    action: string;
    method: 'post' | 'put';
    cancel: string;
    submitLabel: string;
    validSince: string;
    /** The earliest date a version may start on, `YYYY-MM-DD`. */
    minValidSince?: string;
    validSinceHint: string;
    department?: { name: string; address: string };
}

export default function DepartmentForm({
    action,
    method,
    cancel,
    submitLabel,
    validSince,
    minValidSince,
    validSinceHint,
    department,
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
                        <Input
                            id="name"
                            name="name"
                            defaultValue={department?.name}
                            maxLength={255}
                            required
                            autoFocus
                        />
                    </Field>
                    <Field id="address" label="Address" error={errors.address}>
                        <Input
                            id="address"
                            name="address"
                            defaultValue={department?.address}
                            maxLength={256}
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
