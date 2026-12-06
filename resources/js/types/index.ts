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

export interface Employee {
    id: string;
    code: string;
    valid_since: string;
    archived: boolean;
    name: string;
    position: string;
    salary: number;
    created_at: string;
}
