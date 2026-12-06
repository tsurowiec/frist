import { CalendarIcon } from 'lucide-react';
import type { ReactNode, RefObject } from 'react';

import { Button } from '@/components/ui/button';
import { Calendar } from '@/components/ui/calendar';
import { Popover, PopoverAnchor, PopoverContent, PopoverTrigger } from '@/components/ui/popover';

interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    selected?: Date;
    onSelect: (date: Date) => void;
    min?: Date;
    max?: Date;
    disabled?: boolean;
    /** The field to return focus to when the calendar closes. */
    input: RefObject<HTMLInputElement | null>;
    className?: string;
    children: ReactNode;
}

/**
 * A field with a calendar button. The calendar opens on the selected day (or today) with focus on it, so
 * the arrow keys move by day and week, PageUp/PageDown by month, and Shift+PageUp/PageDown by year.
 */
export default function CalendarPopover({
    open,
    onOpenChange,
    selected,
    onSelect,
    min,
    max,
    disabled,
    input,
    className,
    children,
}: Props) {
    const today = new Date();

    return (
        <Popover open={open} onOpenChange={onOpenChange}>
            <PopoverAnchor asChild>
                <div className={className ?? 'flex items-center gap-1'}>
                    {children}
                    <PopoverTrigger asChild>
                        <Button
                            type="button"
                            variant="ghost"
                            size="icon"
                            aria-label="Open calendar"
                            disabled={disabled}
                        >
                            <CalendarIcon />
                        </Button>
                    </PopoverTrigger>
                </div>
            </PopoverAnchor>
            <PopoverContent
                className="w-auto p-0"
                align="start"
                onOpenAutoFocus={(event) => event.preventDefault()}
                onCloseAutoFocus={(event) => {
                    event.preventDefault();
                    input.current?.focus();
                }}
            >
                <Calendar
                    mode="single"
                    selected={selected}
                    defaultMonth={selected}
                    onSelect={(date) => {
                        if (date) {
                            onSelect(date);
                        }

                        onOpenChange(false);
                    }}
                    captionLayout="dropdown"
                    startMonth={min ?? new Date(today.getFullYear() - 100, 0)}
                    endMonth={max ?? new Date(today.getFullYear() + 25, 11)}
                    disabled={[...(min ? [{ before: min }] : []), ...(max ? [{ after: max }] : [])]}
                    weekStartsOn={1}
                    autoFocus
                />
            </PopoverContent>
        </Popover>
    );
}
