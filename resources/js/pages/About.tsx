import SiteLayout from '../layouts/SiteLayout';

const links: { label: string; href: string }[] = [];

export default function About() {
    return (
        <SiteLayout>
            <main className="flex min-h-screen flex-col items-center justify-center gap-12 px-6">
                <h1 className="font-display text-[clamp(5rem,22vw,20rem)] leading-none font-bold tracking-[-0.06em]">
                    Frist
                </h1>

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
