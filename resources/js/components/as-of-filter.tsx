import { router } from '@inertiajs/react';
import { useState } from 'react';

import DatePicker from '@/components/date-picker';
import DateTimePicker from '@/components/date-time-picker';
import { Button } from '@/components/ui/button';
import { Label } from '@/components/ui/label';
import { isDate, isInstant } from '@/lib/dates';

interface Props {
    url: string;
    change: string;
    known: string;
}

/** Picks the point in bitemporal time a page looks from: a change date, and the moment we knew it. */
export default function AsOfFilter({ url, change, known }: Props) {
    const [changeDate, setChangeDate] = useState(change);
    const [knownAt, setKnownAt] = useState(known);
    const [errors, setErrors] = useState<{ change?: string; known?: string }>({});

    return (
        <form
            className="flex flex-wrap items-end gap-3 rounded-lg border p-4"
            onSubmit={(event) => {
                event.preventDefault();

                // The server quietly falls back to today and now for a value it can't read, so a
                // half-typed date has to be stopped here rather than silently replaced.
                const found = {
                    change: isDate(changeDate) ? undefined : 'Enter a whole date.',
                    known: isInstant(knownAt) ? undefined : 'Enter a whole date and time.',
                };
                setErrors(found);

                if (!found.change && !found.known) {
                    router.get(url, { change: changeDate, known: knownAt }, { preserveState: true });
                }
            }}
        >
            <div className="flex flex-col gap-2">
                <Label htmlFor="change">In effect on</Label>
                <DatePicker id="change" value={changeDate} onChange={setChangeDate} invalid={!!errors.change} />
            </div>
            <div className="flex flex-col gap-2">
                <Label htmlFor="known">As known at</Label>
                <DateTimePicker id="known" value={knownAt} onChange={setKnownAt} invalid={!!errors.known} />
            </div>
            <Button type="submit" variant="secondary">
                Show
            </Button>
            <Button type="button" variant="ghost" onClick={() => router.get(url)}>
                Now
            </Button>
            {(errors.change || errors.known) && (
                <p className="basis-full text-sm text-destructive">
                    {[errors.change && `In effect on: ${errors.change}`, errors.known && `As known at: ${errors.known}`]
                        .filter(Boolean)
                        .join(' ')}
                </p>
            )}
        </form>
    );
}
