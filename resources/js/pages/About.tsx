import { Link, usePage } from '@inertiajs/react';

import SiteLayout from '../layouts/SiteLayout';
import type { SharedProps } from '../types';

const links: { label: string; href: string }[] = [];

export default function About() {
    const { user, quote } = usePage<SharedProps & { quote: string | null }>().props;

    return (
        <SiteLayout>
            <Link
                href={user ? '/admin' : '/login'}
                className="absolute top-5 right-6 text-xs text-stone-400/70 transition hover:text-stone-600 dark:text-stone-600 dark:hover:text-stone-400"
            >
                {user ? 'Admin' : 'Log in'}
            </Link>

            <main className="flex min-h-screen flex-col items-center justify-center gap-12 px-6">
                <h1 className="font-display text-[clamp(5rem,22vw,20rem)] leading-none font-bold tracking-[-0.06em]">
                    Frist
                </h1>

                {quote && (
                    <figure className="-mt-4 w-full max-w-screen-2xl text-center">
                        <blockquote className="text-lg text-pretty text-stone-500 italic sm:text-xl dark:text-stone-400">
                            “{quote}”
                        </blockquote>
                    </figure>
                )}

                <nav className="flex min-h-12 flex-wrap items-center justify-center gap-4">
                    {links.map((link) => (
                        <a
                            key={link.href}
                            href={link.href}
                            className="rounded-full border border-stone-900/15 px-6 py-3 text-sm font-medium transition hover:bg-stone-900 hover:text-white dark:border-white/15 dark:hover:bg-white dark:hover:text-stone-900"
                        >
                            {link.label}
                        </a>
                    ))}
                </nav>
            </main>
        </SiteLayout>
    );
}
