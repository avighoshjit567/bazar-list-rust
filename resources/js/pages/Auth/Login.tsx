import { Form, Link } from '@inertiajs/react';

import Brand from '../../components/Brand';
import Button from '../../components/Button';
import TextField from '../../components/TextField';
import PhoneLayout from '../../layouts/PhoneLayout';

export default function Login() {
    return (
        <PhoneLayout>
            <main className="flex grow flex-col gap-8 px-6 pt-16 pb-10">
                <Brand tagline="Log in to see your shopping lists." />

                <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-5">
                    {({ errors, processing }) => (
                        <>
                            <TextField
                                label="Email"
                                name="email"
                                type="email"
                                inputMode="email"
                                autoComplete="email"
                                autoFocus
                                required
                                error={errors.email}
                            />
                            <TextField
                                label="Password"
                                name="password"
                                type="password"
                                autoComplete="current-password"
                                required
                                error={errors.password}
                            />

                            <label className="flex items-center gap-3 text-stone-700">
                                <input
                                    type="checkbox"
                                    name="remember"
                                    defaultChecked
                                    className="size-5 accent-emerald-800"
                                />
                                Keep me logged in on this phone
                            </label>

                            <Button type="submit" disabled={processing}>
                                {processing ? 'Logging in…' : 'Log in'}
                            </Button>
                        </>
                    )}
                </Form>

                <p className="text-center text-stone-600">
                    New here?{' '}
                    <Link href="/register" className="font-medium text-emerald-800 underline underline-offset-4">
                        Create an account
                    </Link>
                </p>
            </main>
        </PhoneLayout>
    );
}
