import DepartmentForm from '@/components/department-form';
import AdminLayout from '@/layouts/AdminLayout';

export default function Create({ today }: { today: string }) {
    return (
        <AdminLayout title="New department">
            <DepartmentForm
                action="/admin/departments"
                method="post"
                cancel="/admin/departments"
                submitLabel="Add department"
                validSince={today}
                validSinceHint="The day this department starts to exist."
            />
        </AdminLayout>
    );
}
