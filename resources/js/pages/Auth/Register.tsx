import { Form, Link } from '@inertiajs/react';

import Brand from '../../components/Brand';
import Button from '../../components/Button';
import TextField from '../../components/TextField';
import PhoneLayout from '../../layouts/PhoneLayout';

export default function Register() {
    return (
        <PhoneLayout>
            <main className="flex grow flex-col gap-8 px-6 pt-16 pb-10">
                <Brand tagline="Create an account to share lists with your household." />

                <Form
                    action="/register"
                    method="post"
                    resetOnError={['password', 'password_confirmation']}
                    className="flex flex-col gap-5"
                >
                    {({ errors, processing }) => (
                        <>
                            <TextField
                                label="Your name"
                                name="name"
                                autoComplete="name"
                                autoFocus
                                required
                                error={errors.name}
                            />
                            <TextField
                                label="Email"
                                name="email"
                                type="email"
                                inputMode="email"
                                autoComplete="email"
                                required
                                error={errors.email}
                            />
                            <TextField
                                label="Password"
                                name="password"
                                type="password"
                                autoComplete="new-password"
                                required
                                error={errors.password}
                            />
                            <TextField
                                label="Password again"
                                name="password_confirmation"
                                type="password"
                                autoComplete="new-password"
                                required
                                error={errors.password_confirmation}
                            />

                            <Button type="submit" disabled={processing}>
                                {processing ? 'Creating account…' : 'Create account'}
                            </Button>
                        </>
                    )}
                </Form>

                <p className="text-center text-stone-600">
                    Already have an account?{' '}
                    <Link href="/login" className="font-medium text-emerald-800 underline underline-offset-4">
                        Log in
                    </Link>
                </p>
            </main>
        </PhoneLayout>
    );
}
