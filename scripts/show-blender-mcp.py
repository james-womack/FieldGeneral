"""Reveal the MCP sidebar after Blender has drawn the 3D viewport."""
import bpy


def show_panel():
    screens = [window.screen for window in bpy.context.window_manager.windows]
    views = [area for screen in screens for area in screen.areas if area.type == "VIEW_3D"]
    if not views or not hasattr(bpy.types, "BLENDERMCP_PT_Panel"):
        print("MCP sidebar unavailable. Check the 3D Viewport and enable MCP for Blender in Preferences.")
        return None
    area = max(views, key=lambda view: view.width * view.height)
    area.spaces.active.show_region_ui = True
    sidebar = next(region for region in area.regions if region.type == "UI")
    # Blender builds the category list only after drawing the open sidebar.
    if sidebar.active_panel_category and not sidebar.is_property_readonly("active_panel_category"):
        sidebar.active_panel_category = "MCP for Blender"
        if sidebar.active_panel_category == "MCP for Blender":
            area.tag_redraw()
            return None
    area.tag_redraw()
    show_panel.retries -= 1
    if show_panel.retries > 0:
        return 0.2
    print("Select MCP for Blender in the right sidebar of the 3D Viewport.")
    return None


show_panel.retries = 15
bpy.app.timers.register(show_panel, first_interval=0.3)
