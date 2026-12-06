import EmployeeForm from '@/components/employee-form';
import AdminLayout from '@/layouts/AdminLayout';

export default function Create({ today }: { today: string }) {
    return (
        <AdminLayout title="New employee">
            <EmployeeForm
                action="/admin/employees"
                method="post"
                cancel="/admin/employees"
                submitLabel="Add employee"
                validSince={today}
                validSinceHint="The day this employee's record starts to apply."
            />
        </AdminLayout>
    );
}
