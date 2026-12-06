import EmployeeForm from '@/components/employee-form';
import AdminLayout from '@/layouts/AdminLayout';
import type { Department, Employee, Position } from '@/types';

interface Props {
    employee: Employee;
    /** When the employee's latest version starts; a change can't start earlier. */
    latest: string;
    positions: Position[];
    departments: Department[];
    today: string;
}

export default function Edit({ employee, latest, positions, departments, today }: Props) {
    return (
        <AdminLayout title={`Change ${employee.name}`}>
            <EmployeeForm
                action={`/admin/employees/${employee.code}`}
                method="put"
                cancel={`/admin/employees/${employee.code}`}
                submitLabel="Record change"
                validSince={today > latest ? today : latest}
                minValidSince={latest}
                validSinceHint={`Saving adds a new version; nothing is overwritten. It can start on ${latest}, when the latest version starts (which corrects that version), or later.`}
                positions={positions}
                departments={departments}
                employee={employee}
            />
        </AdminLayout>
    );
}
