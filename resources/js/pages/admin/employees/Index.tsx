import { Link } from '@inertiajs/react';
import { History, Pencil, Plus } from 'lucide-react';

import ArchiveVersion from '@/components/archive-version';
import AsOfFilter from '@/components/as-of-filter';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AdminLayout from '@/layouts/AdminLayout';
import { formatDateTime } from '@/lib/dates';
import type { Employee, Paginator } from '@/types';

interface Props {
    employees: Paginator<Employee>;
    change: string;
    known: string;
    today: string;
}

export default function Index({ employees, change, known, today }: Props) {
    const query = `?${new URLSearchParams({ change, known })}`;

    return (
        <AdminLayout title="Employees">
            <div className="flex items-center justify-between gap-4">
                <div>
                    <h1 className="font-display text-2xl font-semibold tracking-tight">Employees</h1>
                    <p className="text-sm text-muted-foreground">
                        {employees.total} in effect on {change}, as known at {formatDateTime(known)}.
                    </p>
                </div>
                <Button asChild>
                    <Link href="/admin/employees/create">
                        <Plus /> New employee
                    </Link>
                </Button>
            </div>

            <div className="mt-6">
                <AsOfFilter url="/admin/employees" change={change} known={known} />
            </div>

            {employees.data.length === 0 ? (
                <p className="mt-10 rounded-lg border border-dashed p-10 text-center text-muted-foreground">
                    No employees at this point in time.
                </p>
            ) : (
                <Table className="mt-8">
                    <TableHeader>
                        <TableRow>
                            <TableHead>Name</TableHead>
                            <TableHead>Position</TableHead>
                            <TableHead>Department</TableHead>
                            <TableHead className="text-right">Salary</TableHead>
                            <TableHead className="w-32">In effect from</TableHead>
                            <TableHead className="w-28" />
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        {employees.data.map((employee) => (
                            <TableRow key={employee.id}>
                                <TableCell className="font-medium">{employee.name}</TableCell>
                                <TableCell>{employee.position?.name}</TableCell>
                                <TableCell>{employee.department?.name ?? '—'}</TableCell>
                                <TableCell className="text-right tabular-nums">
                                    {employee.salary.toLocaleString()}
                                </TableCell>
                                <TableCell className="text-muted-foreground">{employee.valid_since}</TableCell>
                                <TableCell>
                                    <div className="flex justify-end gap-1">
                                        <Button variant="ghost" size="icon-sm" asChild>
                                            <Link
                                                href={`/admin/employees/${employee.code}${query}`}
                                                aria-label="History"
                                            >
                                                <History />
                                            </Link>
                                        </Button>
                                        <Button variant="ghost" size="icon-sm" asChild>
                                            <Link href={`/admin/employees/${employee.code}/edit`} aria-label="Edit">
                                                <Pencil />
                                            </Link>
                                        </Button>
                                        <ArchiveVersion
                                            url={`/admin/employees/${employee.code}`}
                                            name={employee.name}
                                            description="Their history is kept. They stop appearing from the chosen date on."
                                            today={today}
                                        />
                                    </div>
                                </TableCell>
                            </TableRow>
                        ))}
                    </TableBody>
                </Table>
            )}

            {employees.last_page > 1 && (
                <nav className="mt-6 flex flex-wrap gap-1">
                    {employees.links.map((link, index) =>
                        link.url ? (
                            <Button key={index} variant={link.active ? 'default' : 'ghost'} size="sm" asChild>
                                <Link href={link.url} dangerouslySetInnerHTML={{ __html: link.label }} />
                            </Button>
                        ) : (
                            <span
                                key={index}
                                className="px-2.5 py-1 text-sm text-muted-foreground"
                                dangerouslySetInnerHTML={{ __html: link.label }}
                            />
                        ),
                    )}
                </nav>
            )}
        </AdminLayout>
    );
}
