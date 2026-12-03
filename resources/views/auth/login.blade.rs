@extends('layouts.app')

@section('content')
<div style="max-width:420px;margin:40px auto;">
    <div class="card" style="padding:32px;">
        <div style="margin-bottom:24px;">
            <h1 style="margin:0 0 6px;font-size:1.5rem;font-weight:800;">Masuk ke KontakManajer</h1>
            <p style="margin:0;color:var(--muted);font-size:0.9rem;">Kelola jejaring profesional Anda dengan aman.</p>
        </div>

        <div style="background:#f1f5f9;border-radius:10px;padding:12px 14px;margin-bottom:20px;font-size:0.82rem;color:#334155;">
            <strong>Akun Demo:</strong><br>
            Email: <code>demo@pakem.my.id</code> &middot; Password: <code>password123</code>
        </div>

        <form method="POST" action="/login" style="display:grid;gap:16px;">
            @csrf
            <div>
                <label class="label" for="email">Email</label>
                <input class="input" id="email" type="email" name="email" value="demo@pakem.my.id" required placeholder="nama@domain.com">
            </div>
            <div>
                <label class="label" for="password">Password</label>
                <input class="input" id="password" type="password" name="password" value="password123" required placeholder="Minimal 6 karakter">
            </div>
            <button type="submit" class="btn btn-primary" style="width:100%;padding:12px;">Masuk Sekarang</button>
        </form>

        <p style="margin:20px 0 0;text-align:center;font-size:0.875rem;color:var(--muted);">
            Belum punya akun? <a href="/register" style="color:var(--primary);font-weight:600;text-decoration:none;">Daftar gratis</a>
        </p>
    </div>
</div>
@endsection
