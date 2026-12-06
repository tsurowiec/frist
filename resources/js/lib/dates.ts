import { format } from 'date-fns';

/** Shows a server timestamp (RFC 3339, usually UTC) in the browser's local time: `2026-12-06 14:30`. */
export function formatDateTime(instant: string) {
    return format(new Date(instant), 'yyyy-MM-dd HH:mm');
}

/** A calendar date as the server reads it: `2026-12-06`. */
export function formatDate(date: Date) {
    return format(date, 'yyyy-MM-dd');
}

/** A moment as the server reads it: RFC 3339 in UTC, without milliseconds. */
export function formatInstant(date: Date) {
    return date.toISOString().replace(/\.\d{3}Z$/, 'Z');
}

/** Whether a value is a whole `YYYY-MM-DD` date, rather than blank or part-typed text. */
export function isDate(value: string) {
    return parseDate(value) !== undefined;
}

/** Whether a value is an RFC 3339 timestamp, rather than blank or part-typed text. */
export function isInstant(value: string) {
    return (
        /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(:\d{2}(\.\d+)?)?(Z|[+-]\d{2}:\d{2})$/.test(value) &&
        !Number.isNaN(new Date(value).getTime())
    );
}

/** Parses `YYYY-MM-DD` as a local date, or `undefined` when it isn't a real date. */
export function parseDate(value: string) {
    const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(value);

    return match ? localDate(Number(match[1]), Number(match[2]), Number(match[3])) : undefined;
}

/**
 * Builds a local date and time, or `undefined` when there is no such moment: Feb 30th, or a time skipped
 * by a daylight saving change.
 */
export function localDate(year: number, month: number, day: number, hour = 0, minute = 0) {
    const date = new Date(2000, 0, 1, hour, minute);
    date.setFullYear(year, month - 1, day);

    const exact =
        date.getFullYear() === year &&
        date.getMonth() === month - 1 &&
        date.getDate() === day &&
        date.getHours() === hour &&
        date.getMinutes() === minute;

    return exact ? date : undefined;
}

export function daysInMonth(year: number, month: number) {
    const date = new Date(2000, 0, 1);
    date.setFullYear(year, month, 0);

    return date.getDate();
}
