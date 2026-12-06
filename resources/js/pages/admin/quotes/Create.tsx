import QuoteForm from '@/components/quote-form';
import AdminLayout from '@/layouts/AdminLayout';

export default function Create() {
    return (
        <AdminLayout title="New quote">
            <QuoteForm action="/admin/quotes" method="post" submitLabel="Add quote" />
        </AdminLayout>
    );
}
