selector_to_html = {"a[href=\"#x2-ultra-new-version\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">1.4.2 </span>X2 Ultra(new version)<a class=\"headerlink\" href=\"#x2-ultra-new-version\" title=\"Link to this heading\">\uf0c1</a></h2><p>Compared with the X2 Ultra, the X2 Ultra(new version) <strong>no longer provides USB Type-A interfaces</strong>. It offers 3 Type-C interfaces instead: 2 on the Orin NX side and 1 on the RK3588 side.</p>", "a[href=\"#id3\"]": "<figure class=\"align-center\" id=\"id3\">\n<a class=\"reference internal image-reference\" href=\"../_images/user_debug_interface_ultra_new.png\"><img alt=\"AgiBot X2 Ultra(new version) User Debug Interface Layout (Numbers 1\u20134 correspond to the table above)\" src=\"../_images/user_debug_interface_ultra_new.png\" style=\"width: 60%;\"/>\n</a>\n<figcaption>\n<p><span class=\"caption-text\">AgiBot X2 Ultra(new version) User Debug Interface Layout (Numbers 1\u20134 correspond to the table above)</span><a class=\"headerlink\" href=\"#id3\" title=\"Link to this image\">\uf0c1</a></p>\n</figcaption>\n</figure>", "a[href=\"#x2-edu\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">1.4.3 </span>X2 EDU<a class=\"headerlink\" href=\"#x2-edu\" title=\"Link to this heading\">\uf0c1</a></h2><p>The X2 EDU is equipped with only one motion control computing unit (RK3588) and no developer computing unit, so it has no Orin NX side interfaces. It also does not support 5G and therefore has no SIM card slot.</p>", "a[href=\"#x2-ultra\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">1.4.1 </span>X2 Ultra<a class=\"headerlink\" href=\"#x2-ultra\" title=\"Link to this heading\">\uf0c1</a></h2>", "a[href=\"#id2\"]": "<figure class=\"align-center\" id=\"id2\">\n<a class=\"reference internal image-reference\" href=\"../_images/user_debug_interface.png\"><img alt=\"AgiBot X2 Ultra User Debug Interface Layout (Numbers 1\u20135 correspond to the table above)\" src=\"../_images/user_debug_interface.png\" style=\"width: 60%;\"/>\n</a>\n<figcaption>\n<p><span class=\"caption-text\">AgiBot X2 Ultra User Debug Interface Layout (Numbers 1\u20135 correspond to the table above)</span><a class=\"headerlink\" href=\"#id2\" title=\"Link to this image\">\uf0c1</a></p>\n</figcaption>\n</figure>", "a[href=\"#id1\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">1.4 </span>User Debug Interfaces<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h1><p>The number and type of USB interfaces vary by version. Confirm the version of your robot before connecting peripherals. Overview of USB interfaces by version:</p>"}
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
