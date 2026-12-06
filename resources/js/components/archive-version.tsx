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
import type { Employee } from '@/types';

export default function ArchiveEmployee({ employee, today }: { employee: Employee; today: string }) {
    const [open, setOpen] = useState(false);
    const [validSince, setValidSince] = useState(today);
    const [error, setError] = useState<string>();
    const [processing, setProcessing] = useState(false);

    const archive = () =>
        router.delete(`/admin/employees/${employee.code}`, {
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
                    <AlertDialogTitle>Archive {employee.name}?</AlertDialogTitle>
                    <AlertDialogDescription>
                        Their history is kept. They stop appearing from the chosen date on.
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <div className="flex flex-col gap-2">
                    <Label htmlFor={`archive-${employee.code}`}>Archived from</Label>
                    <DatePicker
                        id={`archive-${employee.code}`}
                        value={validSince}
                        onChange={setValidSince}
                        invalid={!!error}
                    />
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
