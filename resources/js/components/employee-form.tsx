import { Form, Link } from '@inertiajs/react';

import DatePicker from '@/components/date-picker';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import Field from '@/components/form-field';
import { NativeSelect } from '@/components/ui/native-select';
import type { Department, Position } from '@/types';

interface Props {
    action: string;
    method: 'post' | 'put';
    cancel: string;
    submitLabel: string;
    validSince: string;
    /** The earliest date a version may start on, `YYYY-MM-DD`. */
    minValidSince?: string;
    validSinceHint: string;
    positions: Position[];
    departments: Department[];
    employee?: { name: string; position_id: number; department_code: string | null; salary: number };
}

export default function EmployeeForm({
    action,
    method,
    cancel,
    submitLabel,
    validSince,
    minValidSince,
    validSinceHint,
    positions,
    departments,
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
                    <Field id="position_id" label="Position" error={errors.position_id}>
                        <NativeSelect
                            id="position_id"
                            name="position_id"
                            defaultValue={employee?.position_id ?? ''}
                            aria-invalid={!!errors.position_id}
                            required
                        >
                            <option value="" disabled>
                                Choose a position
                            </option>
                            {positions.map((position) => (
                                <option key={position.id} value={position.id}>
                                    {position.name}
                                </option>
                            ))}
                        </NativeSelect>
                    </Field>
                    <Field
                        id="department_code"
                        label="Department"
                        error={errors.department_code}
                        hint="The department must exist from the day this version starts."
                    >
                        <NativeSelect
                            id="department_code"
                            name="department_code"
                            defaultValue={employee?.department_code ?? ''}
                            aria-invalid={!!errors.department_code}
                        >
                            <option value="">No department</option>
                            {departments.map((department) => (
                                <option key={department.code} value={department.code}>
                                    {department.name}
                                </option>
                            ))}
                            {employee?.department_code &&
                                !departments.some((department) => department.code === employee.department_code) && (
                                    <option value={employee.department_code}>Department no longer in effect</option>
                                )}
                        </NativeSelect>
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
