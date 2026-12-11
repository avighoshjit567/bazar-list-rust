import { Link } from '@inertiajs/react';

import PhoneLayout from '../layouts/PhoneLayout';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <PhoneLayout>
            <main className="flex grow flex-col items-center justify-center gap-2 px-6 text-center">
                <p className="font-serif text-6xl text-emerald-800">{error.status}</p>
                <p className="text-stone-600">{error.message}</p>
                <Link href="/" className="mt-4 font-medium text-emerald-800 underline underline-offset-4">
                    Back to my lists
                </Link>
            </main>
        </PhoneLayout>
    );
}
