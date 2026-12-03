<!DOCTYPE html>
<html lang="id">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{{ $title ?? 'KontakManajer — Pakem' }}</title>
    <link rel="preconnect" href="https://fonts.googleapis.com">
    <link href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700;800&display=swap" rel="stylesheet">
    <style>
        :root {
            --bg: #f8fafc;
            --surface: #ffffff;
            --border: #e2e8f0;
            --text: #0f172a;
            --muted: #64748b;
            --primary: #4f46e5;
            --primary-hover: #4338ca;
            --danger: #dc2626;
            --success: #059669;
        }
        * { box-sizing: border-box; }
        body {
            margin: 0;
            font-family: 'Inter', system-ui, -apple-system, sans-serif;
            background: var(--bg);
            color: var(--text);
            line-height: 1.5;
        }
        .navbar {
            background: rgba(255, 255, 255, 0.9);
            backdrop-filter: blur(12px);
            border-bottom: 1px solid var(--border);
            position: sticky;
            top: 0;
            z-index: 20;
        }
        .nav-inner {
            max-width: 1120px;
            margin: 0 auto;
            padding: 14px 20px;
            display: flex;
            align-items: center;
            justify-content: space-between;
            gap: 16px;
        }
        .brand {
            display: flex;
            align-items: center;
            gap: 10px;
            text-decoration: none;
            color: var(--text);
            font-weight: 800;
            font-size: 1.1rem;
            letter-spacing: -0.02em;
        }
        .brand-badge {
            width: 34px;
            height: 34px;
            border-radius: 10px;
            background: linear-gradient(135deg, #4f46e5, #7c3aed);
            color: #fff;
            display: grid;
            place-items: center;
            font-weight: 800;
            font-size: 0.95rem;
        }
        .container {
            max-width: 1120px;
            margin: 0 auto;
            padding: 28px 20px 64px;
        }
        .card {
            background: var(--surface);
            border: 1px solid var(--border);
            border-radius: 16px;
            box-shadow: 0 1px 3px rgba(15, 23, 42, 0.04);
        }
        .btn {
            display: inline-flex;
            align-items: center;
            justify-content: center;
            gap: 8px;
            padding: 10px 16px;
            border-radius: 10px;
            font-weight: 600;
            font-size: 0.875rem;
            border: 1px solid transparent;
            cursor: pointer;
            text-decoration: none;
            transition: all 0.15s ease;
        }
        .btn-primary { background: var(--primary); color: #fff; }
        .btn-primary:hover { background: var(--primary-hover); }
        .btn-outline { background: #fff; border-color: var(--border); color: var(--text); }
        .btn-outline:hover { background: #f1f5f9; }
        .btn-danger { background: #fef2f2; color: var(--danger); border-color: #fecaca; }
        .btn-danger:hover { background: #fee2e2; }
        .alert {
            padding: 12px 16px;
            border-radius: 12px;
            margin-bottom: 20px;
            font-size: 0.9rem;
            font-weight: 500;
        }
        .alert-success { background: #ecfdf5; border: 1px solid #a7f3d0; color: #065f46; }
        .alert-error { background: #fef2f2; border: 1px solid #fecaca; color: #991b1b; }
        .alert-info { background: #eff6ff; border: 1px solid #bfdbfe; color: #1e40af; }
        .input, .select, .textarea {
            width: 100%;
            padding: 10px 12px;
            border: 1px solid var(--border);
            border-radius: 10px;
            font: inherit;
            font-size: 0.92rem;
            background: #fff;
            color: var(--text);
            transition: border-color 0.15s ease, box-shadow 0.15s ease;
        }
        .input:focus, .select:focus, .textarea:focus {
            outline: none;
            border-color: var(--primary);
            box-shadow: 0 0 0 3px rgba(79, 70, 229, 0.12);
        }
        .label {
            display: block;
            font-size: 0.84rem;
            font-weight: 600;
            margin-bottom: 6px;
            color: #334155;
        }
    </style>
</head>
<body>
    <header class="navbar">
        <div class="nav-inner">
            <a href="/contacts" class="brand">
                <span class="brand-badge">K</span>
                <span>KontakManajer <span style="font-weight:500;color:#64748b;font-size:0.85rem;">by Pakem</span></span>
            </a>
            @auth
            <div style="display:flex;align-items:center;gap:12px;">
                <span style="font-size:0.875rem;color:#475569;">Halo, <strong>{{ $user_name }}</strong></span>
                <a href="/contacts/create" class="btn btn-primary">+ Tambah Kontak</a>
                <form method="POST" action="/logout" style="margin:0;">
                    @csrf
                    <button type="submit" class="btn btn-outline">Keluar</button>
                </form>
            </div>
            @endauth
        </div>
    </header>

    <main class="container">
        @if($flash_success)
            <div class="alert alert-success">{{ $flash_success }}</div>
        @endif
        @if($flash_error)
            <div class="alert alert-error">{{ $flash_error }}</div>
        @endif
        @if($flash_info)
            <div class="alert alert-info">{{ $flash_info }}</div>
        @endif

        @yield('content')
    </main>
</body>
</html>
