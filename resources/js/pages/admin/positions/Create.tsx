import { Form, Link } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import AdminLayout from '@/layouts/AdminLayout';

export default function Create() {
    return (
        <AdminLayout title="New position">
            <Form action="/admin/positions" method="post" className="flex max-w-xl flex-col gap-6">
                {({ errors, processing }) => (
                    <>
                        <div className="flex flex-col gap-2">
                            <Label htmlFor="name">Name</Label>
                            <Input
                                id="name"
                                name="name"
                                maxLength={255}
                                required
                                autoFocus
                                aria-invalid={errors.name ? true : undefined}
                            />
                            {errors.name ? (
                                <span className="text-sm text-destructive">{errors.name}</span>
                            ) : (
                                <span className="text-sm text-muted-foreground">
                                    Choose carefully: a position can't be renamed once added.
                                </span>
                            )}
                        </div>

                        <div className="flex gap-2">
                            <Button type="submit" disabled={processing}>
                                Add position
                            </Button>
                            <Button variant="ghost" asChild>
                                <Link href="/admin/positions">Cancel</Link>
                            </Button>
                        </div>
                    </>
                )}
            </Form>
        </AdminLayout>
    );
}
