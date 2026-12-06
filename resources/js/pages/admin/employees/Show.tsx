import { Link } from '@inertiajs/react';
import { Pencil } from 'lucide-react';

import AsOfFilter from '@/components/as-of-filter';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AdminLayout from '@/layouts/AdminLayout';
import { formatDateTime } from '@/lib/dates';
import type { Employee } from '@/types';

interface Props {
    code: string;
    employee: Employee | null;
    history: Employee[];
    change: string;
    known: string;
}

export default function Show({ code, employee, history, change, known }: Props) {
    const name = employee?.name ?? history[history.length - 1].name;

    return (
        <AdminLayout title={name}>
            <div className="flex items-center justify-between gap-4">
                <div>
                    <h1 className="font-display text-2xl font-semibold tracking-tight">{name}</h1>
                    <p className="font-mono text-xs text-muted-foreground">{code}</p>
                </div>
                <Button variant="secondary" asChild>
                    <Link href={`/admin/employees/${code}/edit`}>
                        <Pencil /> Record change
                    </Link>
                </Button>
            </div>

            <div className="mt-6">
                <AsOfFilter url={`/admin/employees/${code}`} change={change} known={known} />
            </div>

            <section className="mt-6 rounded-lg border p-4">
                <h2 className="text-sm text-muted-foreground">
                    In effect on {change}, as known at {formatDateTime(known)}
                </h2>
                {employee ? (
                    <dl className="mt-3 grid grid-cols-[auto_1fr] gap-x-6 gap-y-1 text-sm">
                        <dt className="text-muted-foreground">Position</dt>
                        <dd>{employee.position?.name}</dd>
                        <dt className="text-muted-foreground">Department</dt>
                        <dd>{employee.department?.name ?? '—'}</dd>
                        <dt className="text-muted-foreground">Salary</dt>
                        <dd className="tabular-nums">{employee.salary.toLocaleString()}</dd>
                        <dt className="text-muted-foreground">Since</dt>
                        <dd>{employee.valid_since}</dd>
                    </dl>
                ) : (
                    <p className="mt-3 text-sm">Not employed at this point in time.</p>
                )}
            </section>

            <h2 className="mt-10 font-display text-lg font-semibold">History</h2>
            <Table className="mt-3">
                <TableHeader>
                    <TableRow>
                        <TableHead className="w-32">In effect from</TableHead>
                        <TableHead className="w-44">Recorded at</TableHead>
                        <TableHead>Name</TableHead>
                        <TableHead>Position</TableHead>
                        <TableHead>Department</TableHead>
                        <TableHead className="text-right">Salary</TableHead>
                        <TableHead className="w-28" />
                    </TableRow>
                </TableHeader>
                <TableBody>
                    {history.map((version, index) => (
                        <TableRow
                            key={version.id}
                            data-state={version.id === employee?.id ? 'selected' : undefined}
                            className={version.archived ? 'text-muted-foreground' : undefined}
                        >
                            <TableCell>{version.valid_since}</TableCell>
                            <TableCell>{formatDateTime(version.created_at)}</TableCell>
                            <TableCell>{version.name}</TableCell>
                            <TableCell>{version.position?.name}</TableCell>
                            <TableCell>{version.department?.name ?? '—'}</TableCell>
                            <TableCell className="text-right tabular-nums">{version.salary.toLocaleString()}</TableCell>
                            <TableCell className="text-xs">
                                {version.archived
                                    ? 'Archived'
                                    : index > 0 && history[index - 1].valid_since === version.valid_since
                                      ? 'Correction'
                                      : null}
                            </TableCell>
                        </TableRow>
                    ))}
                </TableBody>
            </Table>
        </AdminLayout>
    );
}
