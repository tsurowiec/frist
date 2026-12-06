import QuoteForm from '@/components/quote-form';
import AdminLayout from '@/layouts/AdminLayout';
import type { Quote } from '@/types';

export default function Edit({ quote }: { quote: Quote }) {
    return (
        <AdminLayout title="Edit quote">
            <QuoteForm action={`/admin/quotes/${quote.id}`} method="put" body={quote.body} submitLabel="Save" />
        </AdminLayout>
    );
}
