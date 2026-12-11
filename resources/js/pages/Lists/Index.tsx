import { Form, Link, usePage } from '@inertiajs/react';

import Button from '../../components/Button';
import PhoneLayout from '../../layouts/PhoneLayout';

interface ListSummary {
    id: number;
    name: string;
    is_owner: boolean;
    members_count: number;
}

interface Props {
    lists: ListSummary[];
}

export default function Index({ lists }: Props) {
    const { auth } = usePage().props;

    return (
        <PhoneLayout>
            <header className="flex items-center justify-between gap-4 bg-emerald-900 px-5 pt-6 pb-5 text-white">
                <div className="min-w-0">
                    <h1 className="font-serif text-3xl">My lists</h1>
                    <p className="truncate text-sm text-emerald-100">{auth.user?.name}</p>
                </div>
                <Link
                    href="/logout"
                    method="post"
                    as="button"
                    className="shrink-0 rounded-lg border border-white/30 px-3 py-2 text-sm font-medium active:bg-white/10"
                >
                    Log out
                </Link>
            </header>

            <main className="flex grow flex-col gap-6 px-5 py-6">
                <Form action="/lists" method="post" resetOnSuccess className="flex flex-col gap-1.5">
                    {({ errors, processing }) => (
                        <>
                            <label htmlFor="name" className="text-sm font-medium text-stone-700">
                                New list
                            </label>
                            <div className="flex gap-2">
                                <input
                                    id="name"
                                    name="name"
                                    placeholder="Flat 3B"
                                    maxLength={60}
                                    required
                                    autoComplete="off"
                                    aria-invalid={errors.name ? true : undefined}
                                    aria-describedby={errors.name ? 'name-error' : undefined}
                                    className="h-12 min-w-0 grow rounded-xl border border-stone-300 bg-white px-4 text-base outline-none placeholder:text-stone-400 focus:border-emerald-700 focus:ring-2 focus:ring-emerald-700/20 aria-invalid:border-red-600"
                                />
                                <Button type="submit" disabled={processing} className="shrink-0">
                                    Create
                                </Button>
                            </div>
                            {errors.name && (
                                <p id="name-error" className="text-sm text-red-700">
                                    {errors.name}
                                </p>
                            )}
                        </>
                    )}
                </Form>

                {lists.length === 0 ? (
                    <p className="rounded-xl border border-dashed border-stone-300 px-4 py-8 text-center text-stone-600">
                        You have no lists yet. Create your first one above.
                    </p>
                ) : (
                    <ul className="flex flex-col gap-3">
                        {lists.map((list) => (
                            <li key={list.id}>
                                <Link
                                    href={`/lists/${list.id}`}
                                    className="flex items-center justify-between gap-3 rounded-xl border border-stone-200 bg-white px-4 py-3.5 active:bg-stone-100"
                                >
                                    <div className="min-w-0">
                                        <p className="truncate text-lg font-medium">{list.name}</p>
                                        <p className="text-sm text-stone-500">
                                            {list.members_count === 1 ? 'Only you' : `${list.members_count} members`}
                                        </p>
                                    </div>
                                    {list.is_owner && (
                                        <span className="shrink-0 rounded-full bg-emerald-100 px-2.5 py-1 text-xs font-medium text-emerald-900">
                                            Owner
                                        </span>
                                    )}
                                </Link>
                            </li>
                        ))}
                    </ul>
                )}
            </main>
        </PhoneLayout>
    );
}
