import { Link, router } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import { cn } from 'cn';

import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AdminLayout from '@/layouts/AdminLayout';
import type { Position } from '@/types';

export default function Index({ positions }: { positions: Position[] }) {
    return (
        <AdminLayout title="Positions">
            <div className="flex items-center justify-between gap-4">
                <div>
                    <h1 className="font-display text-2xl font-semibold tracking-tight">Positions</h1>
                    <p className="text-sm text-muted-foreground">
                        Positions are never renamed or removed, since past employee records point at them. Deactivate
                        one to stop offering it; employees who hold it keep it.
                    </p>
                </div>
                <Button asChild>
                    <Link href="/admin/positions/create">
                        <Plus /> New position
                    </Link>
                </Button>
            </div>

            {positions.length === 0 ? (
                <p className="mt-10 rounded-lg border border-dashed p-10 text-center text-muted-foreground">
                    No positions yet. Add the first one.
                </p>
            ) : (
                <Table className="mt-8">
                    <TableHeader>
                        <TableRow>
                            <TableHead>Name</TableHead>
                            <TableHead className="w-28 text-right">Employees</TableHead>
                            <TableHead className="w-28">Status</TableHead>
                            <TableHead className="w-32" />
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        {positions.map((position) => (
                            <TableRow
                                key={position.id}
                                className={position.active ? undefined : 'text-muted-foreground'}
                            >
                                <TableCell className={cn('font-medium', !position.active && 'line-through')}>
                                    {position.name}
                                </TableCell>
                                <TableCell className="text-right tabular-nums">{position.employees_count}</TableCell>
                                <TableCell>{position.active ? 'Active' : 'Inactive'}</TableCell>
                                <TableCell className="text-right">
                                    <ToggleActivation position={position} />
                                </TableCell>
                            </TableRow>
                        ))}
                    </TableBody>
                </Table>
            )}
        </AdminLayout>
    );
}

function ToggleActivation({ position }: { position: Position }) {
    const url = `/admin/positions/${position.id}/activation`;
    const toggle = () =>
        position.active ? router.delete(url, { preserveScroll: true }) : router.post(url, {}, { preserveScroll: true });

    return (
        <Button variant="ghost" size="sm" className="w-24" onClick={toggle}>
            {position.active ? 'Deactivate' : 'Activate'}
        </Button>
    );
}
