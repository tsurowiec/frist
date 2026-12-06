import EmployeeForm from '@/components/employee-form';
import AdminLayout from '@/layouts/AdminLayout';
import type { Department, Position } from '@/types';

interface Props {
    positions: Position[];
    departments: Department[];
    today: string;
}

export default function Create({ positions, departments, today }: Props) {
    return (
        <AdminLayout title="New employee">
            <EmployeeForm
                action="/admin/employees"
                method="post"
                cancel="/admin/employees"
                submitLabel="Add employee"
                validSince={today}
                validSinceHint="The day this employee's record starts to apply."
                positions={positions}
                departments={departments}
            />
        </AdminLayout>
    );
}
