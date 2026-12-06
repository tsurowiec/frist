import { Head, Link, usePage } from '@inertiajs/react';
import {
    Building2,
    BriefcaseBusiness,
    Globe,
    LayoutDashboard,
    LogOut,
    Quote,
    Users,
    type LucideIcon,
} from 'lucide-react';
import type { ReactNode } from 'react';

import {
    Sidebar,
    SidebarContent,
    SidebarFooter,
    SidebarGroup,
    SidebarGroupContent,
    SidebarHeader,
    SidebarInset,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
    SidebarProvider,
    SidebarRail,
    SidebarTrigger,
} from '@/components/ui/sidebar';
import { TooltipProvider } from '@/components/ui/tooltip';
import type { SharedProps } from '@/types';

interface Props {
    title: string;
    children: ReactNode;
}

const navigation: { label: string; href: string; icon: LucideIcon }[] = [
    { label: 'Dashboard', href: '/admin', icon: LayoutDashboard },
    { label: 'Quotes', href: '/admin/quotes', icon: Quote },
    { label: 'Employees', href: '/admin/employees', icon: Users },
    { label: 'Departments', href: '/admin/departments', icon: Building2 },
    { label: 'Positions', href: '/admin/positions', icon: BriefcaseBusiness },
];

export default function AdminLayout({ title, children }: Props) {
    const { url, props } = usePage<SharedProps>();

    return (
        <TooltipProvider>
            <Head title={`${title} · Frist Admin`} />

            <SidebarProvider>
                <Sidebar collapsible="icon">
                    <SidebarHeader>
                        <SidebarMenu>
                            <SidebarMenuItem>
                                <SidebarMenuButton size="lg" asChild>
                                    <Link href="/admin">
                                        <span className="flex aspect-square size-8 items-center justify-center rounded-lg bg-sidebar-primary font-display text-lg font-bold text-sidebar-primary-foreground">
                                            F
                                        </span>
                                        <span className="font-display text-xl font-bold tracking-[-0.05em]">Frist</span>
                                    </Link>
                                </SidebarMenuButton>
                            </SidebarMenuItem>
                        </SidebarMenu>
                    </SidebarHeader>

                    <SidebarContent>
                        <SidebarGroup>
                            <SidebarGroupContent>
                                <SidebarMenu>
                                    {navigation.map((item) => (
                                        <SidebarMenuItem key={item.href}>
                                            <SidebarMenuButton
                                                asChild
                                                isActive={isCurrent(url, item.href)}
                                                tooltip={item.label}
                                            >
                                                <Link href={item.href}>
                                                    <item.icon />
                                                    <span>{item.label}</span>
                                                </Link>
                                            </SidebarMenuButton>
                                        </SidebarMenuItem>
                                    ))}
                                </SidebarMenu>
                            </SidebarGroupContent>
                        </SidebarGroup>
                    </SidebarContent>

                    <SidebarFooter>
                        <SidebarMenu>
                            <SidebarMenuItem>
                                <SidebarMenuButton asChild tooltip="View site">
                                    <Link href="/">
                                        <Globe />
                                        <span>View site</span>
                                    </Link>
                                </SidebarMenuButton>
                            </SidebarMenuItem>
                            <SidebarMenuItem>
                                <SidebarMenuButton asChild tooltip="Log out">
                                    <Link href="/logout" method="post" as="button">
                                        <LogOut />
                                        <span className="truncate">Log out · {props.user?.name}</span>
                                    </Link>
                                </SidebarMenuButton>
                            </SidebarMenuItem>
                        </SidebarMenu>
                    </SidebarFooter>

                    <SidebarRail />
                </Sidebar>

                <SidebarInset>
                    <header className="flex h-14 items-center gap-2 border-b px-4">
                        <SidebarTrigger className="-ml-1" />
                        <span className="text-sm font-medium">{title}</span>
                    </header>

                    <div className="flex-1 px-6 py-10 md:px-10">{children}</div>
                </SidebarInset>
            </SidebarProvider>
        </TooltipProvider>
    );
}

function isCurrent(url: string, href: string) {
    const path = url.split('?')[0];

    return href === '/admin' ? path === href : path === href || path.startsWith(`${href}/`);
}
