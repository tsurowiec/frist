import DepartmentForm from '@/components/department-form';
import AdminLayout from '@/layouts/AdminLayout';
import type { Department } from '@/types';

interface Props {
    department: Department;
    /** When the department's latest version starts; a change can't start earlier. */
    latest: string;
    today: string;
}

export default function Edit({ department, latest, today }: Props) {
    return (
        <AdminLayout title={`Change ${department.name}`}>
            <DepartmentForm
                action={`/admin/departments/${department.code}`}
                method="put"
                cancel={`/admin/departments/${department.code}`}
                submitLabel="Record change"
                validSince={today > latest ? today : latest}
                minValidSince={latest}
                validSinceHint={`Saving adds a new version; nothing is overwritten. It can start on ${latest}, when the latest version starts (which corrects that version), or later.`}
                department={department}
            />
        </AdminLayout>
    );
}
