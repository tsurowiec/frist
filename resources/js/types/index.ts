export interface User {
    id: number;
    name: string;
    email: string;
}

export interface SharedProps {
    name: string;
    status: string | null;
    user: User | null;
    [key: string]: unknown;
}

export interface Quote {
    id: number;
    body: string;
    created_at: string;
    updated_at: string;
}

export interface Paginator<T> {
    data: T[];
    current_page: number;
    last_page: number;
    total: number;
    links: { url: string | null; label: string; active: boolean }[];
}

export interface Position {
    id: number;
    name: string;
    active: boolean;
    created_at: string;
    updated_at: string;
    /** How many employees hold it today, when the handler counts it. */
    employees_count?: number;
}

export interface Employee {
    id: string;
    code: string;
    valid_since: string;
    archived: boolean;
    name: string;
    position_id: number;
    /** The department's code; which of its versions applies depends on when you look. */
    department_code: string | null;
    salary: number;
    created_at: string;
    /** Present when the handler eager-loads it. */
    position?: Position;
    /** The department as of the same point in time, when the handler resolves it. */
    department?: Department | null;
}

export interface Department {
    id: string;
    code: string;
    valid_since: string;
    archived: boolean;
    name: string;
    address: string;
    created_at: string;
    /** The headcount as of the same point in time, when the handler counts it. */
    employees_count?: number;
}
