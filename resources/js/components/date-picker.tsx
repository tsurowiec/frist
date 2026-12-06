import { useState } from 'react';

import CalendarPopover from '@/components/calendar-popover';
import { Input } from '@/components/ui/input';
import { dateSegments, useSegments } from '@/hooks/use-segments';
import { cn } from '@/lib/utils';
import { formatDate, parseDate } from '@/lib/dates';

interface Props {
    id?: string;
    /** Submits the date as `YYYY-MM-DD` under this name, so the field works inside an Inertia `<Form>`. */
    name?: string;
    /**
     * `YYYY-MM-DD`, or `''` for none. Pass it with `onChange` to control the field; the field may hand
     * back text that isn't a date yet (like `2026-MM-06`), so check it with `isDate` before using it.
     */
    value?: string;
    defaultValue?: string;
    onChange?: (value: string) => void;
    onBlur?: () => void;
    /** The earliest and latest allowed dates, `YYYY-MM-DD`: other dates are greyed out and marked invalid. */
    min?: string;
    max?: string;
    invalid?: boolean;
    disabled?: boolean;
    required?: boolean;
    className?: string;
}

/**
 * A date field that always reads and writes `YYYY-MM-DD`, whatever the browser's locale: typed one
 * segment at a time, or picked from a calendar (Alt+↓ or the button). Pairs with a `civil::Date` field
 * on the server.
 */
export default function DatePicker({
    id,
    name,
    value,
    defaultValue = '',
    onChange,
    onBlur,
    min,
    max,
    invalid,
    disabled,
    required,
    className,
}: Props) {
    const [own, setOwn] = useState(defaultValue);
    const [open, setOpen] = useState(false);
    const current = value ?? own;

    const commit = (next: string) => {
        setOwn(next);
        onChange?.(next);
    };

    const segments = useSegments({
        specs: dateSegments,
        value: current,
        parse: splitDate,
        serialize: ([year, month, day]) => {
            const date = `${year}-${month}-${day}`;

            return parseDate(date) ? date : undefined;
        },
        onChange: commit,
        onOpen: () => setOpen(true),
        onBlur,
    });

    const outOfRange = parseDate(current) !== undefined && ((!!min && current < min) || (!!max && current > max));

    return (
        <CalendarPopover
            open={open}
            onOpenChange={setOpen}
            selected={parseDate(current)}
            onSelect={(date) => commit(formatDate(date))}
            min={min ? parseDate(min) : undefined}
            max={max ? parseDate(max) : undefined}
            disabled={disabled}
            input={segments.input}
            className={cn('flex items-center gap-1', className)}
        >
            <Input
                {...segments.inputProps}
                id={id}
                disabled={disabled}
                aria-required={required || undefined}
                aria-invalid={invalid || segments.invalid || outOfRange || undefined}
                className="w-28 tabular-nums caret-transparent"
            />
            {name && <input type="hidden" name={name} value={segments.value} />}
        </CalendarPopover>
    );
}

function splitDate(value: string) {
    const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(value);

    return match ? match.slice(1) : ['', '', ''];
}
