import { useState } from 'react';

import { Input } from '@/components/ui/input';
import { timeSegments, useSegments } from '@/hooks/use-segments';
import { cn } from '@/lib/utils';

interface Props {
    id?: string;
    /** Submits the time as 24-hour `HH:mm` under this name, so the field works inside an Inertia `<Form>`. */
    name?: string;
    /** `HH:mm`, or `''` for none. Pass it with `onChange` to control the field; it may hand back part-typed text. */
    value?: string;
    defaultValue?: string;
    onChange?: (value: string) => void;
    onBlur?: () => void;
    invalid?: boolean;
    disabled?: boolean;
    required?: boolean;
    className?: string;
}

/** A 24-hour `HH:mm` time of day, typed one segment at a time. Pairs with a `civil::Time` field on the server. */
export default function TimeInput({
    id,
    name,
    value,
    defaultValue = '',
    onChange,
    onBlur,
    invalid,
    disabled,
    required,
    className,
}: Props) {
    const [own, setOwn] = useState(defaultValue);

    const segments = useSegments({
        specs: timeSegments,
        value: value ?? own,
        parse: splitTime,
        serialize: ([hour, minute]) => `${hour}:${minute}`,
        onChange: (next) => {
            setOwn(next);
            onChange?.(next);
        },
        onBlur,
    });

    return (
        <>
            <Input
                {...segments.inputProps}
                id={id}
                disabled={disabled}
                aria-required={required || undefined}
                aria-invalid={invalid || segments.invalid || undefined}
                className={cn('w-16 tabular-nums caret-transparent', className)}
            />
            {name && <input type="hidden" name={name} value={segments.value} />}
        </>
    );
}

function splitTime(value: string) {
    const match = /^(\d{2}):(\d{2})$/.exec(value);

    return match ? match.slice(1) : ['', ''];
}
