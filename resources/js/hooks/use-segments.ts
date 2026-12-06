import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';

import { daysInMonth } from '@/lib/dates';

/** One numeric part of a segmented field, like the year of a date or the minutes of a time. */
export interface SegmentSpec {
    /** Shown while the segment is blank; its length is the segment's number of digits. */
    placeholder: string;
    /** The text between this segment and the next. */
    separator: string;
    min: number;
    max: (parts: string[]) => number;
    /** Whether ↑/↓ wrap around at the ends (months, hours) or stop (years). */
    wraps: boolean;
    /** The value ↑/↓ fill a blank segment with. */
    now: (date: Date) => number;
}

const year: SegmentSpec = {
    placeholder: 'YYYY',
    separator: '-',
    min: 1,
    max: () => 9999,
    wraps: false,
    now: (date) => date.getFullYear(),
};

const month: SegmentSpec = {
    placeholder: 'MM',
    separator: '-',
    min: 1,
    max: () => 12,
    wraps: true,
    now: (date) => date.getMonth() + 1,
};

const day: SegmentSpec = {
    placeholder: 'DD',
    separator: '',
    min: 1,
    max: ([y, m]) => (y.length === 4 && m.length === 2 ? daysInMonth(Number(y), Number(m)) : 31),
    wraps: true,
    now: (date) => date.getDate(),
};

const hour: SegmentSpec = {
    placeholder: 'HH',
    separator: ':',
    min: 0,
    max: () => 23,
    wraps: true,
    now: (date) => date.getHours(),
};

const minute: SegmentSpec = {
    placeholder: 'mm',
    separator: '',
    min: 0,
    max: () => 59,
    wraps: true,
    now: (date) => date.getMinutes(),
};

export const dateSegments = [year, month, day];
export const timeSegments = [hour, minute];
export const dateTimeSegments = [year, month, { ...day, separator: ' ' }, hour, minute];

interface Options {
    specs: SegmentSpec[];
    /** The field's value: a valid value, `''`, or text the user typed that isn't one yet. */
    value: string;
    /** Splits a value into one digit string per segment (all blank for no value). Keep it module-level. */
    parse: (value: string) => string[];
    /** Turns complete segments back into a value, or `undefined` when they don't make a valid one. */
    serialize: (parts: string[]) => string | undefined;
    /**
     * Receives what the field holds after every edit: the serialized value when it's valid, `''` when
     * every segment is blank, and otherwise the text as shown (like `2026-MM-06`), so whatever reads
     * the value sees the same thing the user does and can reject it.
     */
    onChange: (value: string) => void;
    /** Alt+↓, for fields with a picker. */
    onOpen?: () => void;
    onBlur?: () => void;
}

/**
 * Drives a text input that is edited one segment at a time, like a native date input: typing replaces
 * only the segment the caret is on and moves on once it's full; ←/→ (or a separator key) change segment;
 * ↑/↓ step it; Backspace clears it. Focusing selects the first segment, clicking selects the one clicked.
 *
 * The field never changes what the user typed on its own: an incomplete or impossible value stays on
 * screen, is reported as typed, and is marked invalid once the user leaves the field.
 */
export function useSegments({ specs, value, parse, serialize, onChange, onOpen, onBlur }: Options) {
    const [parts, setParts] = useState(() => parse(value));
    const [active, setActive] = useState(0);
    const [focused, setFocused] = useState(false);
    const input = useRef<HTMLInputElement>(null);
    const typed = useRef('');
    const pointer = useRef(false);
    const reported = useRef(value);

    const ranges = useMemo(() => segmentRanges(specs), [specs]);
    const display = textOf(specs, parts);
    const empty = parts.every((part) => part === '');
    const valid = empty || (isComplete(specs, parts) && serialize(parts) !== undefined);

    // Only a value set from outside (a calendar pick, a reset) replaces the segments; the value this
    // field reported itself may be part-typed text that `parse` can't read back.
    useEffect(() => {
        if (value !== reported.current) {
            reported.current = value;
            setParts(parse(value));
        }
    }, [value, parse]);

    useLayoutEffect(() => {
        if (focused && document.activeElement === input.current) {
            input.current?.setSelectionRange(...ranges[active]);
        }
    }, [display, active, focused, ranges]);

    const select = (index: number) => input.current?.setSelectionRange(...ranges[index]);

    const valueOf = (next: string[]) => {
        if (next.every((part) => part === '')) {
            return '';
        }

        return (isComplete(specs, next) ? serialize(next) : undefined) ?? textOf(specs, next);
    };

    const update = (next: string[]) => {
        setParts(next);
        reported.current = valueOf(next);
        onChange(reported.current);
    };

    /** Pads a part-typed two-digit segment when leaving it (`1` → `01`); a part-typed year stays as is. */
    const settle = (base: string[], index: number) => {
        const spec = specs[index];
        const part = base[index];

        if (part === '' || part.length === spec.placeholder.length || spec.placeholder.length !== 2) {
            return base;
        }

        const next = [...base];
        next[index] = pad(clamp(Number(part), spec.min, spec.max(base)), 2);

        return next;
    };

    const move = (index: number, base = parts) => {
        const settled = settle(base, active);

        if (settled !== base) {
            update(settled);
        }

        typed.current = '';
        setActive(index);
        select(index);
    };

    const type = (digit: string) => {
        const spec = specs[active];
        const width = spec.placeholder.length;
        const digits = typed.current + digit;
        const number = Number(digits);
        const next = [...parts];
        const max = spec.max(next);
        const full = digits.length === width || number * 10 > max;

        next[active] = full ? pad(clamp(number, spec.min, max), width) : digits;
        update(next);

        if (full && active < specs.length - 1) {
            move(active + 1, next);
        } else {
            typed.current = full ? '' : digits;
        }
    };

    const step = (delta: number) => {
        const spec = specs[active];
        const width = spec.placeholder.length;
        const next = [...parts];

        if (next[active] === '') {
            next[active] = pad(spec.now(new Date()), width);
        } else {
            const max = spec.max(next);
            const number = Number(next[active]) + delta;
            next[active] = pad(spec.wraps ? wrap(number, spec.min, max) : clamp(number, spec.min, max), width);
        }

        typed.current = '';
        update(next);
    };

    const clear = () => {
        if (parts[active] === '' && active > 0) {
            move(active - 1);

            return;
        }

        const next = [...parts];
        next[active] = '';
        typed.current = '';
        update(next);
    };

    /** Takes a whole pasted value, like `20261206` or `2026/12/06 14:30`; anything else is ignored. */
    const paste = (raw: string) => {
        const digits = raw.replace(/\D/g, '');
        const widths = specs.map((spec) => spec.placeholder.length);

        if (digits.length !== widths.reduce((sum, width) => sum + width, 0)) {
            return;
        }

        let start = 0;
        typed.current = '';
        update(widths.map((width) => digits.slice(start, (start += width))));
    };

    const onKeyDown = (event: React.KeyboardEvent<HTMLInputElement>) => {
        const { key } = event;
        const last = specs.length - 1;

        if (event.ctrlKey || event.metaKey || ['Tab', 'Enter', 'Escape'].includes(key)) {
            return;
        }

        if (event.altKey && key === 'ArrowDown') {
            onOpen?.();
        } else if (/^\d$/.test(key)) {
            type(key);
        } else if (key === 'ArrowLeft' || key === 'Home') {
            move(key === 'Home' ? 0 : Math.max(active - 1, 0));
        } else if (key === 'ArrowRight' || key === 'End' || ['-', '/', '.', ':', ' '].includes(key)) {
            move(key === 'End' ? last : Math.min(active + 1, last));
        } else if (key === 'ArrowUp' || key === 'ArrowDown') {
            step(key === 'ArrowUp' ? 1 : -1);
        } else if (key === 'Backspace' || key === 'Delete') {
            clear();
        } else if (key.length > 1) {
            return;
        }

        event.preventDefault();
    };

    const inputProps = {
        ref: input,
        value: focused || !empty ? display : '',
        placeholder: specs.map((spec) => spec.placeholder + spec.separator).join(''),
        inputMode: 'numeric' as const,
        autoComplete: 'off',
        spellCheck: false,
        onKeyDown,
        onChange: (event: React.ChangeEvent<HTMLInputElement>) => paste(event.target.value),
        onPaste: (event: React.ClipboardEvent<HTMLInputElement>) => {
            event.preventDefault();
            paste(event.clipboardData.getData('text'));
        },
        onMouseDown: () => {
            pointer.current = true;
        },
        onMouseUp: () => {
            pointer.current = false;
            move(segmentAt(ranges, input.current?.selectionStart ?? 0));
        },
        onFocus: () => {
            setFocused(true);

            if (!pointer.current) {
                typed.current = '';
                setActive(0);
                // Browsers select the whole field after a keyboard focus; narrow it once they're done.
                requestAnimationFrame(() => select(0));
            }
        },
        onBlur: () => {
            setFocused(false);
            typed.current = '';

            const settled = settle(parts, active);

            if (settled !== parts) {
                update(settled);
            }

            onBlur?.();
        },
    };

    return {
        inputProps,
        /** What the field holds right now, as `onChange` reports it; submit this. */
        value: valueOf(parts),
        /** Whether the user left the field holding something that isn't a valid value. */
        invalid: !valid && !focused,
        parts,
        input,
    };
}

function textOf(specs: SegmentSpec[], parts: string[]) {
    return specs
        .map((spec, index) => parts[index] + spec.placeholder.slice(parts[index].length) + spec.separator)
        .join('');
}

function segmentRanges(specs: SegmentSpec[]) {
    let start = 0;

    return specs.map((spec) => {
        const range: [number, number] = [start, start + spec.placeholder.length];
        start = range[1] + spec.separator.length;

        return range;
    });
}

function segmentAt(ranges: [number, number][], position: number) {
    const index = ranges.findIndex(([, end]) => position <= end);

    return index === -1 ? ranges.length - 1 : index;
}

function isComplete(specs: SegmentSpec[], parts: string[]) {
    return specs.every((spec, index) => parts[index].length === spec.placeholder.length);
}

function pad(number: number, width: number) {
    return String(number).padStart(width, '0');
}

function clamp(number: number, min: number, max: number) {
    return Math.min(Math.max(number, min), max);
}

function wrap(number: number, min: number, max: number) {
    const size = max - min + 1;

    return ((((number - min) % size) + size) % size) + min;
}
