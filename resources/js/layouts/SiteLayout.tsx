import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface Props {
    title?: string;
    children: ReactNode;
}

export default function SiteLayout({ title, children }: Props) {
    return (
        <>
            <Head title={title ? `${title} · Frist` : 'Frist'} />

            <div className="min-h-screen bg-stone-50 bg-[radial-gradient(ellipse_at_top,color-mix(in_oklab,var(--color-orange-100)_35%,transparent),transparent_60%)] font-sans text-stone-900 antialiased dark:bg-stone-950 dark:bg-[radial-gradient(ellipse_at_top,color-mix(in_oklab,var(--color-orange-500)_6%,transparent),transparent_60%)] dark:text-stone-100">
                {children}
            </div>
        </>
    );
}
