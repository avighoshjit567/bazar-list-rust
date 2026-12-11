import '@inertiajs/core';

export interface AuthUser {
    id: number;
    name: string;
    email: string;
}

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: {
            name: string;
            status: string | null;
            auth: { user: AuthUser | null };
        };
    }
}
