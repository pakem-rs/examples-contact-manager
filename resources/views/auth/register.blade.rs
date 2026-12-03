@extends('layouts.app')

@section('content')
<div style="max-width:440px;margin:32px auto;">
    <div class="card" style="padding:32px;">
        <div style="margin-bottom:24px;">
            <h1 style="margin:0 0 6px;font-size:1.5rem;font-weight:800;">Buat Akun Baru</h1>
            <p style="margin:0;color:var(--muted);font-size:0.9rem;">Mulai rapikan daftar kontak pribadi & bisnis Anda.</p>
        </div>

        <form method="POST" action="/register" style="display:grid;gap:15px;">
            @csrf
            <div>
                <label class="label" for="name">Nama Lengkap</label>
                <input class="input" id="name" type="text" name="name" required placeholder="Contoh: Siti Rahmawati">
            </div>
            <div>
                <label class="label" for="email">Email</label>
                <input class="input" id="email" type="email" name="email" required placeholder="siti@perusahaan.id">
            </div>
            <div>
                <label class="label" for="password">Password</label>
                <input class="input" id="password" type="password" name="password" required minlength="6" placeholder="Minimal 6 karakter">
            </div>
            <div>
                <label class="label" for="password_confirmation">Konfirmasi Password</label>
                <input class="input" id="password_confirmation" type="password" name="password_confirmation" required minlength="6">
            </div>
            <button type="submit" class="btn btn-primary" style="width:100%;padding:12px;">Daftar Akun</button>
        </form>

        <p style="margin:20px 0 0;text-align:center;font-size:0.875rem;color:var(--muted);">
            Sudah terdaftar? <a href="/login" style="color:var(--primary);font-weight:600;text-decoration:none;">Masuk di sini</a>
        </p>
    </div>
</div>
@endsection
