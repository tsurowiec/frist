import { Link } from '@inertiajs/react';
import { History, Pencil, Plus } from 'lucide-react';

import ArchiveVersion from '@/components/archive-version';
import AsOfFilter from '@/components/as-of-filter';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AdminLayout from '@/layouts/AdminLayout';
import { formatDateTime } from '@/lib/dates';
import type { Department, Paginator } from '@/types';

interface Props {
    departments: Paginator<Department>;
    change: string;
    known: string;
    today: string;
}

export default function Index({ departments, change, known, today }: Props) {
    const query = `?${new URLSearchParams({ change, known })}`;

    return (
        <AdminLayout title="Departments">
            <div className="flex items-center justify-between gap-4">
                <div>
                    <h1 className="font-display text-2xl font-semibold tracking-tight">Departments</h1>
                    <p className="text-sm text-muted-foreground">
                        {departments.total} in effect on {change}, as known at {formatDateTime(known)}.
                    </p>
                </div>
                <Button asChild>
                    <Link href="/admin/departments/create">
                        <Plus /> New department
                    </Link>
                </Button>
            </div>

            <div className="mt-6">
                <AsOfFilter url="/admin/departments" change={change} known={known} />
            </div>

            {departments.data.length === 0 ? (
                <p className="mt-10 rounded-lg border border-dashed p-10 text-center text-muted-foreground">
                    No departments at this point in time.
                </p>
            ) : (
                <Table className="mt-8">
                    <TableHeader>
                        <TableRow>
                            <TableHead>Name</TableHead>
                            <TableHead>Address</TableHead>
                            <TableHead className="text-right">Employees</TableHead>
                            <TableHead className="w-32">In effect from</TableHead>
                            <TableHead className="w-28" />
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        {departments.data.map((department) => (
                            <TableRow key={department.id}>
                                <TableCell className="font-medium">{department.name}</TableCell>
                                <TableCell className="whitespace-normal">{department.address}</TableCell>
                                <TableCell className="text-right tabular-nums">{department.employees_count}</TableCell>
                                <TableCell className="text-muted-foreground">{department.valid_since}</TableCell>
                                <TableCell>
                                    <div className="flex justify-end gap-1">
                                        <Button variant="ghost" size="icon-sm" asChild>
                                            <Link
                                                href={`/admin/departments/${department.code}${query}`}
                                                aria-label="History"
                                            >
                                                <History />
                                            </Link>
                                        </Button>
                                        <Button variant="ghost" size="icon-sm" asChild>
                                            <Link href={`/admin/departments/${department.code}/edit`} aria-label="Edit">
                                                <Pencil />
                                            </Link>
                                        </Button>
                                        <ArchiveVersion
                                            url={`/admin/departments/${department.code}`}
                                            name={department.name}
                                            description="Its history is kept. It stops appearing from the chosen date on. Employees must be moved out first."
                                            today={today}
                                        />
                                    </div>
                                </TableCell>
                            </TableRow>
                        ))}
                    </TableBody>
                </Table>
            )}

            {departments.last_page > 1 && (
                <nav className="mt-6 flex flex-wrap gap-1">
                    {departments.links.map((link, index) =>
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
