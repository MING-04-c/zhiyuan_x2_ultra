selector_to_html = {"a[href=\"#id6\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\">Safety Notes<a class=\"headerlink\" href=\"#id6\" title=\"Link to this heading\">\uf0c1</a></h2>", "a[href=\"#id5\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\">Power Management Topic<a class=\"headerlink\" href=\"#id5\" title=\"Link to this heading\">\uf0c1</a></h2><p><code class=\"docutils literal notranslate\"><span class=\"pre\">pmu_bool_status</span></code> Boolean Bit Definitions:</p>", "a[href=\"../FASM/diag_codes.html\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">5.3.3 </span>Diagnostic Code Reference<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h1><p><strong>This page lists diagnostic codes open to secondary development users, for parsing the <code class=\"docutils literal notranslate\"><span class=\"pre\">diag_code</span></code> field when subscribing to the <code class=\"docutils literal notranslate\"><span class=\"pre\">/aima/hds/diag_code_list</span></code> topic.</strong></p><p>Diagnostic codes are pushed in real-time via HDS topic interfaces. See <a class=\"reference internal\" href=\"../FASM/fault.html\"><span class=\"std std-doc\">Fault Handling</span></a> for field descriptions. See <a class=\"reference internal\" href=\"../FASM/fault.html#post-processing-signal\"><span class=\"std std-ref\">Fault Handling - Post-processing Signal</span></a> for the full <code class=\"docutils literal notranslate\"><span class=\"pre\">robot_sig</span></code> value table.</p>", "a[href=\"#pmu\"]": "<h1 class=\"tippy-header\" style=\"margin-top: 0;\"><span class=\"section-number\">5.4.2 </span>Power Management Unit (PMU)<a class=\"headerlink\" href=\"#pmu\" title=\"Link to this heading\">\uf0c1</a></h1><p><strong>The Power Management Unit interface provides monitoring and management of the robot\u2019s power system, including battery status, voltage and current monitoring, and more.</strong></p>", "a[href=\"#id3\"]": "<h3 class=\"tippy-header\" style=\"margin-top: 0;\">Power Management<a class=\"headerlink\" href=\"#id3\" title=\"Link to this heading\">\uf0c1</a></h3>", "a[href=\"#id4\"]": "<h3 class=\"tippy-header\" style=\"margin-top: 0;\">System Monitoring<a class=\"headerlink\" href=\"#id4\" title=\"Link to this heading\">\uf0c1</a></h3>", "a[href=\"../interactor/lights.html#led-state-topic\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\">LED Strip State Topic<a class=\"headerlink\" href=\"#led-state-topic\" title=\"Link to this heading\">\uf0c1</a></h2>", "a[href=\"#id2\"]": "<h3 class=\"tippy-header\" style=\"margin-top: 0;\">Battery Monitoring<a class=\"headerlink\" href=\"#id2\" title=\"Link to this heading\">\uf0c1</a></h3>", "a[href=\"#id1\"]": "<h2 class=\"tippy-header\" style=\"margin-top: 0;\">Core Features<a class=\"headerlink\" href=\"#id1\" title=\"Link to this heading\">\uf0c1</a></h2><h3>Battery Monitoring<a class=\"headerlink\" href=\"#id2\" title=\"Link to this heading\">\uf0c1</a></h3>"}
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
