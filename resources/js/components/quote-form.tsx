import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';

import { Button } from '@/components/ui/button';
import { Label } from '@/components/ui/label';
import { Textarea } from '@/components/ui/textarea';

const maxLength = 256;

interface Props {
    action: string;
    method: 'post' | 'put';
    body?: string;
    submitLabel: string;
}

export default function QuoteForm({ action, method, body = '', submitLabel }: Props) {
    const [text, setText] = useState(body);

    return (
        <Form action={action} method={method} className="flex max-w-2xl flex-col gap-6">
            {({ errors, processing }) => (
                <>
                    <div className="flex flex-col gap-2">
                        <Label htmlFor="body">Quote</Label>
                        <Textarea
                            id="body"
                            name="body"
                            value={text}
                            onChange={(event) => setText(event.target.value)}
                            maxLength={maxLength}
                            rows={4}
                            required
                            autoFocus
                            aria-invalid={errors.body ? true : undefined}
                        />
                        <div className="flex justify-between gap-4 text-sm">
                            <span className="text-destructive">{errors.body}</span>
                            <span className="text-muted-foreground tabular-nums">
                                {text.length}/{maxLength}
                            </span>
                        </div>
                    </div>

                    <div className="flex gap-2">
                        <Button type="submit" disabled={processing}>
                            {submitLabel}
                        </Button>
                        <Button variant="ghost" asChild>
                            <Link href="/admin/quotes">Cancel</Link>
                        </Button>
                    </div>
                </>
            )}
        </Form>
    );
}
