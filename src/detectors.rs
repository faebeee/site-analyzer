use crate::models::{Detection, PageContext};

type CheckFn = fn(&PageContext) -> bool;

struct Detector {
    name: &'static str,
    category: &'static str,
    check: CheckFn,
}

const DETECTORS: &[Detector] = &[
    // --- Web servers ---
    Detector { name: "nginx", category: "Web Server", check: |c| c.header_contains("server", "nginx") },
    Detector { name: "Apache", category: "Web Server", check: |c| c.header_contains("server", "apache") },
    Detector { name: "Microsoft IIS", category: "Web Server", check: |c| c.header_contains("server", "iis") },
    Detector { name: "Caddy", category: "Web Server", check: |c| c.header_contains("server", "caddy") },
    Detector { name: "LiteSpeed", category: "Web Server", check: |c| c.header_contains("server", "litespeed") },
    Detector { name: "Cowboy (Erlang)", category: "Web Server", check: |c| c.header_contains("server", "cowboy") },
    Detector { name: "Kestrel (.NET)", category: "Web Server", check: |c| c.header_contains("server", "kestrel") },

    // --- CDN / Edge / Hosting ---
    Detector { name: "Cloudflare", category: "CDN/Proxy", check: |c| c.has_header("cf-ray") || c.header_contains("server", "cloudflare") },
    Detector { name: "Fastly", category: "CDN/Proxy", check: |c| c.has_header("x-served-by") && c.header_contains("x-served-by", "cache") || c.has_header("fastly-restarts") },
    Detector { name: "Vercel", category: "Hosting", check: |c| c.has_header("x-vercel-id") || c.header_contains("server", "vercel") },
    Detector { name: "Netlify", category: "Hosting", check: |c| c.header_contains("server", "netlify") || c.has_header("x-nf-request-id") },
    Detector { name: "GitHub Pages", category: "Hosting", check: |c| c.header_contains("server", "github.com") },
    Detector { name: "Amazon S3/CloudFront", category: "CDN/Proxy", check: |c| c.has_header("x-amz-cf-id") || c.header_contains("server", "amazons3") },

    // --- Languages / runtimes ---
    Detector { name: "PHP", category: "Language", check: |c| c.header_contains("x-powered-by", "php") || c.cookies_contain("phpsessid") },
    Detector { name: "ASP.NET", category: "Language", check: |c| c.header_contains("x-powered-by", "asp.net") || c.has_header("x-aspnet-version") || c.cookies_contain("asp.net_sessionid") },
    Detector { name: "Express (Node.js)", category: "Language", check: |c| c.header_contains("x-powered-by", "express") },
    Detector { name: "Ruby on Rails", category: "Framework", check: |c| c.cookies_contain("_rails") || c.header_contains("x-powered-by", "rails") || c.has_header("x-runtime") },
    Detector { name: "Python (Werkzeug/Flask)", category: "Language", check: |c| c.header_contains("server", "werkzeug") },
    Detector { name: "Java (JSP/Servlet)", category: "Language", check: |c| c.cookies_contain("jsessionid") },

    // --- CMS ---
    Detector { name: "WordPress", category: "CMS", check: |c| {
        c.html_contains("/wp-content/") || c.html_contains("/wp-includes/") || c.html_contains("wp-json")
            || c.html_contains("name=\"generator\" content=\"wordpress")
    }},
    Detector { name: "Drupal", category: "CMS", check: |c| c.html_contains("sites/default/files") || c.html_contains("drupal.settings") || c.header_contains("x-generator", "drupal") },
    Detector { name: "Joomla", category: "CMS", check: |c| c.html_contains("content=\"joomla") || c.html_contains("/media/jui/") },
    Detector { name: "Shopify", category: "CMS", check: |c| c.html_contains("cdn.shopify.com") || c.has_header("x-shopify-stage") },
    Detector { name: "Magento", category: "CMS", check: |c| c.html_contains("mage/cookies.js") || c.cookies_contain("mage-cache-sessid") },
    Detector { name: "Ghost", category: "CMS", check: |c| c.html_contains("content=\"ghost") || c.header_contains("x-powered-by", "hivehash") },

    // --- PHP frameworks ---
    Detector { name: "Laravel", category: "Framework", check: |c| c.cookies_contain("laravel_session") || c.cookies_contain("xsrf-token") },
    Detector { name: "Symfony", category: "Framework", check: |c| c.cookies_contain("symfony") },
    Detector { name: "CodeIgniter", category: "Framework", check: |c| c.cookies_contain("ci_session") },

    // --- JS frameworks / meta-frameworks ---
    Detector { name: "Next.js", category: "Framework", check: |c| {
        c.html_contains("__next_data__") || c.any_asset_url_contains("/_next/static") || c.header_contains("x-powered-by", "next.js")
    }},
    Detector { name: "Nuxt.js", category: "Framework", check: |c| c.html_contains("__nuxt__") || c.any_asset_url_contains("/_nuxt/") },
    Detector { name: "React", category: "Framework", check: |c| {
        c.html_contains("id=\"root\"") && (c.any_asset_body_contains("react") || c.html_contains("data-reactroot"))
            || c.any_asset_url_contains("react-dom")
    }},
    Detector { name: "Vue.js", category: "Framework", check: |c| c.html_contains("id=\"app\"") && c.any_asset_body_contains("vue") || c.html_contains("v-cloak") },
    Detector { name: "Angular", category: "Framework", check: |c| c.html_contains("ng-version") || c.html_contains("ng-app") },
    Detector { name: "Svelte", category: "Framework", check: |c| c.any_asset_body_contains("svelte-") },
    Detector { name: "jQuery", category: "JS Library", check: |c| c.any_asset_url_contains("jquery") || c.any_asset_body_contains("jquery") },
    Detector { name: "Gatsby", category: "Framework", check: |c| c.html_contains("id=\"___gatsby\"") },

    // --- CSS frameworks ---
    Detector { name: "Bootstrap", category: "CSS Framework", check: |c| {
        c.any_asset_url_contains("bootstrap.min.css")
            || c.any_asset_url_contains("bootstrap.bundle")
            || c.any_asset_url_contains("bootstrap.css")
            || c.any_asset_body_contains("* bootstrap v")
            || c.html_contains("class=\"container-fluid\"")
            || c.html_contains("navbar-toggler")
    }},
    Detector { name: "Tailwind CSS", category: "CSS Framework", check: |c| c.any_asset_url_contains("tailwind") || c.any_asset_body_contains("tailwindcss") },
    Detector { name: "Bulma", category: "CSS Framework", check: |c| c.any_asset_url_contains("bulma") },
    Detector { name: "Foundation", category: "CSS Framework", check: |c| c.any_asset_url_contains("foundation") },

    // --- Analytics / Tag managers ---
    Detector { name: "Google Analytics", category: "Analytics", check: |c| c.html_contains("google-analytics.com") || c.html_contains("gtag(") },
    Detector { name: "Google Tag Manager", category: "Analytics", check: |c| c.html_contains("googletagmanager.com") },
    Detector { name: "Facebook Pixel", category: "Analytics", check: |c| c.html_contains("connect.facebook.net") },
    Detector { name: "Hotjar", category: "Analytics", check: |c| c.html_contains("hotjar.com") },
];

pub fn detect(ctx: &PageContext) -> Vec<Detection> {
    let mut results = Vec::new();
    for d in DETECTORS {
        if (d.check)(ctx) {
            results.push(Detection {
                category: d.category.to_string(),
                name: d.name.to_string(),
            });
        }
    }
    results
}
