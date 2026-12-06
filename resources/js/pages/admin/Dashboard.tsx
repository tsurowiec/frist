import { usePage } from '@inertiajs/react';

import AdminLayout from '../../layouts/AdminLayout';
import type { SharedProps } from '../../types';

export default function Dashboard() {
    const { user } = usePage<SharedProps>().props;

    return (
        <AdminLayout title="Dashboard">
            <h1 className="font-display text-3xl font-semibold tracking-tight">Welcome back, {user?.name}</h1>
            <p className="mt-2 text-muted-foreground">Blog, portfolio and referrals will be managed from here.</p>
        </AdminLayout>
    );
}
