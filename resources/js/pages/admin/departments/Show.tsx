import { Link } from '@inertiajs/react';
import { Pencil } from 'lucide-react';

import AsOfFilter from '@/components/as-of-filter';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AdminLayout from '@/layouts/AdminLayout';
import { formatDateTime } from '@/lib/dates';
import type { Department, Employee } from '@/types';

interface Props {
    code: string;
    department: Department | null;
    employees: Employee[];
    history: Department[];
    change: string;
    known: string;
}

export default function Show({ code, department, employees, history, change, known }: Props) {
    const name = department?.name ?? history[history.length - 1].name;

    return (
        <AdminLayout title={name}>
            <div className="flex items-center justify-between gap-4">
                <div>
                    <h1 className="font-display text-2xl font-semibold tracking-tight">{name}</h1>
                    <p className="font-mono text-xs text-muted-foreground">{code}</p>
                </div>
                <Button variant="secondary" asChild>
                    <Link href={`/admin/departments/${code}/edit`}>
                        <Pencil /> Record change
                    </Link>
                </Button>
            </div>

            <div className="mt-6">
                <AsOfFilter url={`/admin/departments/${code}`} change={change} known={known} />
            </div>

            <section className="mt-6 rounded-lg border p-4">
                <h2 className="text-sm text-muted-foreground">
                    In effect on {change}, as known at {formatDateTime(known)}
                </h2>
                {department ? (
                    <>
                        <dl className="mt-3 grid grid-cols-[auto_1fr] gap-x-6 gap-y-1 text-sm">
                            <dt className="text-muted-foreground">Address</dt>
                            <dd>{department.address}</dd>
                            <dt className="text-muted-foreground">Since</dt>
                            <dd>{department.valid_since}</dd>
                        </dl>
                        <h3 className="mt-4 text-sm font-medium">Employees ({employees.length})</h3>
                        {employees.length === 0 ? (
                            <p className="mt-1 text-sm text-muted-foreground">
                                Nobody works here at this point in time.
                            </p>
                        ) : (
                            <ul className="mt-1 text-sm">
                                {employees.map((employee) => (
                                    <li key={employee.id}>
                                        <Link
                                            href={`/admin/employees/${employee.code}?${new URLSearchParams({ change, known })}`}
                                            className="underline-offset-4 hover:underline"
                                        >
                                            {employee.name}
                                        </Link>{' '}
                                        <span className="text-muted-foreground">{employee.position?.name}</span>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </>
                ) : (
                    <p className="mt-3 text-sm">The department doesn't exist at this point in time.</p>
                )}
            </section>

            <h2 className="mt-10 font-display text-lg font-semibold">History</h2>
            <Table className="mt-3">
                <TableHeader>
                    <TableRow>
                        <TableHead className="w-32">In effect from</TableHead>
                        <TableHead className="w-44">Recorded at</TableHead>
                        <TableHead>Name</TableHead>
                        <TableHead>Address</TableHead>
                        <TableHead className="w-28" />
                    </TableRow>
                </TableHeader>
                <TableBody>
                    {history.map((version, index) => (
                        <TableRow
                            key={version.id}
                            data-state={version.id === department?.id ? 'selected' : undefined}
                            className={version.archived ? 'text-muted-foreground' : undefined}
                        >
                            <TableCell>{version.valid_since}</TableCell>
                            <TableCell>{formatDateTime(version.created_at)}</TableCell>
                            <TableCell>{version.name}</TableCell>
                            <TableCell className="whitespace-normal">{version.address}</TableCell>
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
