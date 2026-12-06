import { useState } from 'react';

import CalendarPopover from '@/components/calendar-popover';
import { Input } from '@/components/ui/input';
import { dateTimeSegments, useSegments } from '@/hooks/use-segments';
import { formatInstant, isInstant, localDate } from '@/lib/dates';
import { cn } from '@/lib/utils';

interface Props {
    id?: string;
    /** Submits the moment as RFC 3339 in UTC (`2026-12-06T13:30:00Z`) under this name. */
    name?: string;
    /** An RFC 3339 timestamp, or `''` for none. Pass it with `onChange` to control the field. */
    value?: string;
    defaultValue?: string;
    /**
     * Receives the moment as RFC 3339 in UTC, `''` when cleared, or the text as shown while it isn't a
     * moment yet; check it with `isInstant` before using it.
     */
    onChange?: (value: string) => void;
    onBlur?: () => void;
    /** The earliest and latest allowed moments, as RFC 3339 timestamps: others are marked invalid. */
    min?: string;
    max?: string;
    invalid?: boolean;
    disabled?: boolean;
    required?: boolean;
    className?: string;
}

/**
 * A moment in time, shown and typed as `YYYY-MM-DD HH:mm` in the browser's time zone, and exchanged with
 * the server as a UTC timestamp, so it pairs with a `Timestamp` field. A time skipped by a daylight saving
 * change is invalid.
 */
export default function DateTimePicker({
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
    const selected = isInstant(current) ? new Date(current) : undefined;
    const outOfRange =
        selected !== undefined && ((!!min && selected < new Date(min)) || (!!max && selected > new Date(max)));

    const commit = (next: string) => {
        setOwn(next);
        onChange?.(next);
    };

    const segments = useSegments({
        specs: dateTimeSegments,
        value: current,
        parse: splitLocal,
        serialize: (parts) => {
            const date = localDate(...(parts.map(Number) as [number, number, number, number, number]));

            return date ? formatInstant(date) : undefined;
        },
        onChange: commit,
        onOpen: () => setOpen(true),
        onBlur,
    });

    const pick = (day: Date) => {
        const [, , , hour, minute] = segments.parts;
        const time = hour.length === 2 && minute.length === 2 ? [Number(hour), Number(minute)] : [0, 0];
        const date = localDate(day.getFullYear(), day.getMonth() + 1, day.getDate(), ...(time as [number, number]));

        if (date) {
            commit(formatInstant(date));
        }
    };

    return (
        <CalendarPopover
            open={open}
            onOpenChange={setOpen}
            selected={selected}
            onSelect={pick}
            min={min ? startOfDay(new Date(min)) : undefined}
            max={max ? new Date(max) : undefined}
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
                className="w-40 tabular-nums caret-transparent"
            />
            {name && <input type="hidden" name={name} value={segments.value} />}
        </CalendarPopover>
    );
}

function splitLocal(value: string) {
    const date = isInstant(value) ? new Date(value) : undefined;

    if (!date) {
        return ['', '', '', '', ''];
    }

    return [
        String(date.getFullYear()).padStart(4, '0'),
        String(date.getMonth() + 1).padStart(2, '0'),
        String(date.getDate()).padStart(2, '0'),
        String(date.getHours()).padStart(2, '0'),
        String(date.getMinutes()).padStart(2, '0'),
    ];
}

function startOfDay(date: Date) {
    return new Date(date.getFullYear(), date.getMonth(), date.getDate());
}
