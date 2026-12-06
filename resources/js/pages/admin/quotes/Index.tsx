import { Link, router } from '@inertiajs/react';
import { Pencil, Plus, Trash2 } from 'lucide-react';

import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
    AlertDialogTrigger,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AdminLayout from '@/layouts/AdminLayout';
import type { Paginator, Quote } from '@/types';

export default function Index({ quotes }: { quotes: Paginator<Quote> }) {
    return (
        <AdminLayout title="Quotes">
            <div className="flex items-center justify-between gap-4">
                <div>
                    <h1 className="font-display text-2xl font-semibold tracking-tight">Quotes</h1>
                    <p className="text-sm text-muted-foreground">
                        One of these is shown on the home page each day. {quotes.total} in total.
                    </p>
                </div>
                <Button asChild>
                    <Link href="/admin/quotes/create">
                        <Plus /> New quote
                    </Link>
                </Button>
            </div>

            {quotes.data.length === 0 ? (
                <p className="mt-10 rounded-lg border border-dashed p-10 text-center text-muted-foreground">
                    No quotes yet. Add the first one.
                </p>
            ) : (
                <Table className="mt-8">
                    <TableHeader>
                        <TableRow>
                            <TableHead>Quote</TableHead>
                            <TableHead className="w-32">Added</TableHead>
                            <TableHead className="w-24" />
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        {quotes.data.map((quote) => (
                            <TableRow key={quote.id}>
                                <TableCell className="whitespace-normal">{quote.body}</TableCell>
                                <TableCell className="text-muted-foreground">
                                    {new Date(quote.created_at).toLocaleDateString()}
                                </TableCell>
                                <TableCell>
                                    <div className="flex justify-end gap-1">
                                        <Button variant="ghost" size="icon-sm" asChild>
                                            <Link href={`/admin/quotes/${quote.id}/edit`} aria-label="Edit">
                                                <Pencil />
                                            </Link>
                                        </Button>
                                        <DeleteQuote quote={quote} />
                                    </div>
                                </TableCell>
                            </TableRow>
                        ))}
                    </TableBody>
                </Table>
            )}

            {quotes.last_page > 1 && (
                <nav className="mt-6 flex flex-wrap gap-1">
                    {quotes.links.map((link, index) =>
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

function DeleteQuote({ quote }: { quote: Quote }) {
    return (
        <AlertDialog>
            <AlertDialogTrigger asChild>
                <Button variant="ghost" size="icon-sm" aria-label="Delete">
                    <Trash2 />
                </Button>
            </AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>Delete this quote?</AlertDialogTitle>
                    <AlertDialogDescription>“{quote.body}”</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>Cancel</AlertDialogCancel>
                    <AlertDialogAction
                        variant="destructive"
                        onClick={() => router.delete(`/admin/quotes/${quote.id}`, { preserveScroll: true })}
                    >
                        Delete
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
