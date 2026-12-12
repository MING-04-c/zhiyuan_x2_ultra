selector_to_html = {"a[href=\"#x2-ultra-new-version\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">1.4.2 </span>X2 Ultra(new version)\uff08\u65d7\u8230\u7115\u65b0\u7248\uff09<a class=\"headerlink\" href=\"#x2-ultra-new-version\" title=\"Link to this heading\">\uf0c1</a></h2><p>\u76f8\u6bd4\u65d7\u8230\u7248\uff0c\u7115\u65b0\u7248<strong>\u4e0d\u518d\u63d0\u4f9b USB Type-A \u63a5\u53e3</strong>\uff0c\u6539\u4e3a 3 \u4e2a Type-C\uff1aOrin NX \u4fa7 2 \u4e2a\u3001RK3588 \u4fa7 1 \u4e2a\u3002</p>", "a[href=\"#id2\"]": "<figure class=\"align-center\" id=\"id2\">\n<a class=\"reference internal image-reference\" href=\"../_images/user_debug_interface.png\"><img alt=\"\u7075\u7280 X2 Ultra \u7528\u6237\u8c03\u8bd5\u63a5\u53e3\u5e03\u5c40\u793a\u610f\uff08\u7f16\u53f7 1\u20135 \u5bf9\u5e94\u4e0a\u8868\uff09\" src=\"../_images/user_debug_interface.png\" style=\"width: 60%;\"/>\n</a>\n<figcaption>\n<p><span class=\"caption-text\">\u7075\u7280 X2 Ultra \u7528\u6237\u8c03\u8bd5\u63a5\u53e3\u5e03\u5c40\u793a\u610f\uff08\u7f16\u53f7 1\u20135 \u5bf9\u5e94\u4e0a\u8868\uff09</span><a class=\"headerlink\" href=\"#id2\" title=\"Link to this image\">\uf0c1</a></p>\n</figcaption>\n</figure>", "a[href=\"#x2-ultra\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">1.4.1 </span>X2 Ultra\uff08\u65d7\u8230\u7248\uff09<a class=\"headerlink\" href=\"#x2-ultra\" title=\"Link to this heading\">\uf0c1</a></h2>", "a[href=\"#id3\"]": "<figure class=\"align-center\" id=\"id3\">\n<a class=\"reference internal image-reference\" href=\"../_images/user_debug_interface_ultra_new.png\"><img alt=\"\u7075\u7280 X2 Ultra(new version) \u7528\u6237\u8c03\u8bd5\u63a5\u53e3\u5e03\u5c40\u793a\u610f\uff08\u7f16\u53f7 1\u20134 \u5bf9\u5e94\u4e0a\u8868\uff09\" src=\"../_images/user_debug_interface_ultra_new.png\" style=\"width: 60%;\"/>\n</a>\n<figcaption>\n<p><span class=\"caption-text\">\u7075\u7280 X2 Ultra(new version) \u7528\u6237\u8c03\u8bd5\u63a5\u53e3\u5e03\u5c40\u793a\u610f\uff08\u7f16\u53f7 1\u20134 \u5bf9\u5e94\u4e0a\u8868\uff09</span><a class=\"headerlink\" href=\"#id3\" title=\"Link to this image\">\uf0c1</a></p>\n</figcaption>\n</figure>", "a[href=\"#x2-edu\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">1.4.3 </span>X2 EDU\uff08\u4eba\u4eba\u9020\u7248\uff09<a class=\"headerlink\" href=\"#x2-edu\" title=\"Link to this heading\">\uf0c1</a></h2><p>\u4eba\u4eba\u9020\u7248\u4ec5\u914d\u5907\u4e00\u5757\u8fd0\u63a7\u8ba1\u7b97\u5355\u5143\uff08RK3588\uff09\uff0c\u65e0\u5f00\u53d1\u8ba1\u7b97\u5355\u5143\uff0c\u56e0\u6b64\u6ca1\u6709 Orin NX \u4fa7\u63a5\u53e3\uff1b\u540c\u65f6\u4e0d\u652f\u6301 5G\uff0c\u65e0 SIM \u5361\u5ea7\u3002</p>", "a[href=\"#id1\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">1.4 </span>\u7528\u6237\u8c03\u8bd5\u63a5\u53e3<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h1><p>\u4e0d\u540c\u7248\u672c\u7684 USB \u63a5\u53e3\u6570\u91cf\u4e0e\u5f62\u6001\u5b58\u5728\u5dee\u5f02\uff0c\u63a5\u5165\u5916\u8bbe\u524d\u8bf7\u5148\u786e\u8ba4\u672c\u673a\u7248\u672c\u3002\u5404\u7248\u672c USB \u63a5\u53e3\u603b\u89c8\uff1a</p>"}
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
