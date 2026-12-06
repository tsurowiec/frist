import { Form, Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import SiteLayout from '../../layouts/SiteLayout';

export default function Login() {
    return (
        <SiteLayout title="Log in">
            <main className="flex min-h-screen flex-col items-center justify-center px-6">
                <Link href="/" className="font-display text-4xl font-bold tracking-[-0.05em]">
                    Frist
                </Link>

                <Form
                    action="/login"
                    method="post"
                    resetOnError={['password']}
                    className="mt-10 flex w-full max-w-sm flex-col gap-5"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field label="Email" error={errors.email}>
                                <input
                                    type="email"
                                    name="email"
                                    autoComplete="username"
                                    autoFocus
                                    required
                                    className={inputClass}
                                />
                            </Field>

                            <Field label="Password" error={errors.password}>
                                <input
                                    type="password"
                                    name="password"
                                    autoComplete="current-password"
                                    required
                                    className={inputClass}
                                />
                            </Field>

                            <label className="flex items-center gap-2 text-sm text-stone-600 dark:text-stone-400">
                                <input
                                    type="checkbox"
                                    name="remember"
                                    value="1"
                                    className="accent-orange-700 dark:accent-orange-500"
                                />
                                Remember me
                            </label>

                            <button
                                type="submit"
                                disabled={processing}
                                className="mt-2 rounded-lg bg-orange-800 px-4 py-2.5 text-sm font-medium text-white transition hover:bg-orange-700 disabled:opacity-60 dark:bg-orange-600 dark:hover:bg-orange-500"
                            >
                                Log in
                            </button>
                        </>
                    )}
                </Form>
            </main>
        </SiteLayout>
    );
}

const inputClass =
    'w-full rounded-lg border border-stone-900/15 bg-white px-3 py-2 text-sm outline-none transition focus:border-orange-700 focus:ring-2 focus:ring-orange-700/20 dark:border-white/15 dark:bg-white/5 dark:focus:border-orange-500 dark:focus:ring-orange-500/25';

function Field({ label, error, children }: { label: string; error?: string; children: ReactNode }) {
    return (
        <label className="flex flex-col gap-1.5 text-sm font-medium">
            {label}
            {children}
            {error && <span className="font-normal text-red-600 dark:text-red-400">{error}</span>}
        </label>
    );
}
