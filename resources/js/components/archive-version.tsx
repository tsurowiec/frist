import { router } from '@inertiajs/react';
import { Archive } from 'lucide-react';
import { useState } from 'react';

import {
    AlertDialog,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
    AlertDialogTrigger,
} from '@/components/ui/alert-dialog';
import DatePicker from '@/components/date-picker';
import { Button } from '@/components/ui/button';
import { Label } from '@/components/ui/label';
interface Props {
    /** The resource's URL; archiving sends a DELETE to it. */
    url: string;
    name: string;
    description: string;
    today: string;
}

/** Archives a bitemporal entity from a chosen date on, by recording a tombstone version. */
export default function ArchiveVersion({ url, name, description, today }: Props) {
    const [open, setOpen] = useState(false);
    const [validSince, setValidSince] = useState(today);
    const [error, setError] = useState<string>();
    const [processing, setProcessing] = useState(false);

    const archive = () =>
        router.delete(url, {
            data: { valid_since: validSince },
            preserveScroll: true,
            onStart: () => setProcessing(true),
            onFinish: () => setProcessing(false),
            onSuccess: () => setOpen(false),
            onError: (errors) => setError(errors.valid_since),
        });

    return (
        <AlertDialog
            open={open}
            onOpenChange={(next) => {
                setOpen(next);
                setError(undefined);
            }}
        >
            <AlertDialogTrigger asChild>
                <Button variant="ghost" size="icon-sm" aria-label="Archive">
                    <Archive />
                </Button>
            </AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>Archive {name}?</AlertDialogTitle>
                    <AlertDialogDescription>{description}</AlertDialogDescription>
                </AlertDialogHeader>
                <div className="flex flex-col gap-2">
                    <Label htmlFor={`archive-${url}`}>Archived from</Label>
                    <DatePicker id={`archive-${url}`} value={validSince} onChange={setValidSince} invalid={!!error} />
                    {error && <span className="text-sm text-destructive">{error}</span>}
                </div>
                <AlertDialogFooter>
                    <AlertDialogCancel>Cancel</AlertDialogCancel>
                    <Button variant="destructive" onClick={archive} disabled={processing}>
                        Archive
                    </Button>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
