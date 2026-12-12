selector_to_html = {"a[href=\"#id1\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">5.3 </span>Fault &amp; System Management Module<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h1><p><strong>AgiBot X2 SDK Fault &amp; System Management Module \u2013 Providing fault diagnostics and system management capabilities</strong></p><p>The Fault &amp; System Management module is a key component of the AgiBot X2 SDK, providing fault diagnostics and system-level management capabilities. Through these interfaces, developers can promptly detect and handle robot faults, manage permissions, monitor system status, and ensure safe and stable operation.</p>", "a[href=\"sudo.html\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">5.3.2 </span>Permission Management (Coming Soon)<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h1>", "a[href=\"diag_codes.html\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">5.3.3 </span>Diagnostic Code Reference<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h1><p><strong>This page lists diagnostic codes open to secondary development users, for parsing the <code class=\"docutils literal notranslate\"><span class=\"pre\">diag_code</span></code> field when subscribing to the <code class=\"docutils literal notranslate\"><span class=\"pre\">/aima/hds/diag_code_list</span></code> topic.</strong></p><p>Diagnostic codes are pushed in real-time via HDS topic interfaces. See <a class=\"reference internal\" href=\"fault.html\"><span class=\"std std-doc\">Fault Handling</span></a> for field descriptions. See <a class=\"reference internal\" href=\"fault.html#post-processing-signal\"><span class=\"std std-ref\">Fault Handling - Post-processing Signal</span></a> for the full <code class=\"docutils literal notranslate\"><span class=\"pre\">robot_sig</span></code> value table.</p>", "a[href=\"fault.html\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">5.3.1 </span>Fault Handling<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h1><p><strong>The fault handling sub-module is implemented by the Health Diagnostic System (HDS), providing real-time subscription to diagnostic codes, alert codes, and post-processing signals during robot operation, as well as a query interface for historical events.</strong></p>"}
skip_classes = ["headerlink", "sd-stretched-link"]

window.onload = function () {
    for (const [select, tip_html] of Object.entries(selector_to_html)) {
        const links = document.querySelectorAll(` ${select}`);
        for (const link of links) {
            if (skip_classes.some(c => link.classList.contains(c))) {
                continue;
            }

            tippy(link, {
                content: tip_html,
                allowHTML: true,
                arrow: true,
                placement: 'auto-start', maxWidth: 500, interactive: false, theme: 'material', duration: [300, 200], delay: [200, 100],

            });
        };
    };
    console.log("tippy tips loaded!");
};
