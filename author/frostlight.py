"""Author Frostlight with the Starforge Drift Python CDK."""

from math import tau
from pathlib import Path
from random import Random

from starforge import builders as b

ROOT = Path(__file__).resolve().parents[1] / "docs"
SIZE = (20, 11.25)


def point(x, y, z=0):
    """Convert painted landmark coordinates to positive-up world units."""
    return (
        x / 1672 * 20 - 10,
        5.625 - y / 940 * 11.25,
        z,
    )


def surface(scene):
    scene.sprite(
        "ground",
        asset_id="terrain",
        pos=(0, 0, -1),
        size=SIZE,
    )
    scene.attach_landscape(
        "ground",
        water_rgb=0x085C7C,
        glint=(0.26, 0.81, 0.96),
    )
    scene.attach_sprite_relief(
        "ground", asset_id="relief"
    )


def daylight(scene):
    lamps = []
    for i, (x, y) in enumerate(
        [
            (424, 570),
            (1103, 266),
            (1018, 96),
            (525, 290),
            (468, 166),
            (278, 305),
            (1374, 132),
        ]
    ):
        name = f"lantern{i}"
        lamps.append(name)
        scene.point_light(
            name,
            pos=point(x, y, 0.4),
            radius=2.4,
            intensity=2.7,
            color=(1, 0.45, 0.12)
            if i < 6
            else (0.12, 0.95, 1),
        )
    return b.solar_cycle(
        start_hour=14,
        seconds_per_day=64,
        lamps=lamps,
        night_tint=(0.13, 0.19, 0.37),
    )


def companion(scene):
    scene.point_light(
        "wisp",
        pos=(0, 0, 1.2),
        asset_id="spark",
        size=(1.4, 1.4),
        radius=3.8,
        intensity=1.65,
        color=(0.28, 0.84, 1),
    )
    scene.attach_orbit(
        "wisp",
        target="keeper",
        radii=(0.78, 0.52),
        speed=1.65,
        offset=(0, 0.52),
    )
    scene.attach_point_light_animation(
        "wisp",
        period_seconds=3.2,
        radius=(3.2, 4.4),
        intensity=(1.15, 2.15),
    )


def shadows(scene):
    # Painted landmarks become world-space cylinders for the moving light.
    blockers = [
        (825, 347, 22, 0.64),
        (501, 479, 19, 0.53),
        (904, 543, 28, 0.75),
        (1022, 476, 30, 0.96),
        (757, 299, 12, 1.3),
        (1084, 460, 10, 1.3),
        (1140, 331, 10, 1.5),
        (367, 643, 12, 1.5),
    ]
    scene.attach_light_shadows(
        "wisp",
        elevation=1.28,
        half_width=0.23,
        casters=[
            b.shadow_caster(
                *point(x, y)[:2], r / 83.6, h
            )
            for x, y, r, h in blockers
        ],
    )
    scene.attach_light_bounce(
        "wisp", strength=0.85, reach=1.25
    )


def sparks(scene):
    scene.attach_diagnostics("keeper")
    for i, (x, y) in enumerate(
        [(502, 620), (832, 386), (1110, 338)]
    ):
        scene.point_light(
            f"ember{i}",
            pos=point(x, y, 1.1),
            asset_id="spark",
            size=(0.9, 0.9),
            radius=1,
            intensity=1.05,
            color=(1, 0.56, 0.1),
        )

        scene.attach_orbit(
            f"ember{i}",
            target="keeper",
            radii=(0.66, 0.4),
            speed=2,
            phase=i * tau / 3,
            pickup_radius=0.9,
        )


def garden(scene):
    rng = Random(562)
    beds = [
        (490, 489),
        (641, 414),
        (553, 721),
        (848, 505),
        (1015, 334),
        (908, 240),
        (387, 591),
        (706, 681),
        (1160, 281),
    ]
    flowers = []
    for i in range(54):
        x, y = beds[i % len(beds)]
        name = f"plant{i}"
        flowers.append(name)
        scene.sprite(
            name,
            asset_id=("aster", "buttercup", "iris")[
                rng.randrange(3)
            ],
            pos=point(
                x + rng.randint(-47, 47),
                y + rng.randint(-16, 16) - 16,
                0.1,
            ),
            size=(0.33, 0.48 + rng.random() * 0.24),
        )
    return flowers


def autumn(scene):
    rng = Random(941)
    piles = [
        (690, 511),
        (558, 601),
        (789, 473),
        (845, 392),
        (1016, 377),
        (455, 655),
        (1100, 348),
        (600, 495),
        (920, 407),
    ]
    leaves = []
    for i in range(108):
        x, y = piles[i % len(piles)]
        name = f"leaf{i}"
        leaves.append(name)
        scene.sprite(
            name,
            asset_id=("maple", "copper", "ochre")[
                rng.randrange(3)
            ],
            pos=point(
                x + rng.randint(-66, 66),
                y + rng.randint(-36, 36),
                0.28,
            ),
            size=(0.23, 0.19),
            flip_x=bool(i % 2),
        )
    scene.particle_emitter(
        "scatter",
        sprite_asset_id="maple",
        spawn_count=5,
        max_live_particles=80,
        lifetime_secs=(0.46, 0.74),
        velocity_min=(-1.6, 1.7, 0),
        velocity_max=(1.6, 3.1, 0),
        acceleration=(0.5, -8, 0),
        start_size=0.23,
        end_size=0.11,
    )
    return leaves


def storm(scene):
    pools = []
    for i, (x, y) in enumerate(
        [
            (630, 557),
            (835, 422),
            (492, 645),
            (746, 484),
            (936, 376),
            (1113, 324),
        ]
    ):
        name = f"pool{i}"
        pools.append(name)
        scene.sprite(
            name,
            asset_id="puddle",
            pos=point(x, y, -0.53),
            size=(1.83 - i * 0.11, 0.55),
        )
    streaks = []
    rng = Random(108)
    for i in range(148):
        name = f"rain{i}"
        streaks.append(name)
        scene.sprite(
            name,
            asset_id="rain",
            pos=(rng.uniform(-11.6, 10), 0, 2),
            size=(0.084, rng.uniform(0.28, 0.55)),
            color=(1, 1, 1, 0.87),
        )
    return pools, streaks


def seasons(scene, sun):
    pools, streaks = storm(scene)
    effects = b.seasonal_effects(
        plants=garden(scene),
        leaves=autumn(scene),
        leaf_burst="scatter",
        puddles=pools,
        rain_streaks=streaks,
        flashes=[38.4, 43.6],
        thunder_event="storm.thunder",
        thunder_delay=0.85,
    )
    scene.attach_weather(
        "ground",
        paving=["ground"],
        track_spacing=0.26,
        effects=effects,
        particle_acceleration=0.8,
        leaf_layers=["layer0", "layer1"],
        growth_layers=["layer2"],
        solar=sun,
        phases=[
            b.weather_phase(
                12,
                snowfall=0.84,
                leaf_rate=-0.12,
                wind_strength=0.5,
            ),
            b.weather_phase(5),
            b.weather_phase(10, thaw=1),
            b.weather_phase(9, growth_rate=0.14),
            b.weather_phase(
                10,
                rain=1,
                wind_strength=1,
                growth_rate=-0.14,
            ),
            b.weather_phase(
                12, leaf_rate=0.1, wind_strength=0.8
            ),
            b.weather_phase(6),
        ],
        repeat=True,
    )


def soundtrack(game):
    # Rendered from the Music Design recipe in author/.
    game.audio_asset(
        "theme",
        "assets/deep_theme.wav",
        duration_secs=12,
        sample_rate=44100,
        channels=1,
        loop_start_secs=0,
        loop_end_secs=12,
        source_hash="5d3da31331651ca9c753db1c36d5d62a5d410f1b3400337149a56b0ad3392841",
        confidentiality="public",
        review_state="approved",
    )
    game.audio_bus("music", "Music")
    game.audio_cue(
        "trail_theme",
        asset_id="theme",
        bus_id="music",
        volume=0.62,
        looping=True,
    )
    game.scene_audio(
        "background",
        cue_id="trail_theme",
        scene_id="crossing",
    )
    game.audio_asset(
        "rumble",
        "assets/thunder.wav",
        duration_secs=4.8,
        sample_rate=48000,
        channels=2,
        source_hash="ee690859b781dba1ee1bddc2a9a87ba1d9c3f9ef7f60c7edc1fef4e4fe040091",
        confidentiality="public",
        review_state="approved",
    )
    game.audio_bus("weather", "Weather")
    game.audio_cue(
        "thunder",
        asset_id="rumble",
        bus_id="weather",
        volume=0.95,
    )
    game.event_audio(
        "strike",
        cue_id="thunder",
        event_id="storm.thunder",
    )


def project():
    scene = b.scene("crossing", "Frostlight").camera(
        pos=(0, 0, 10), half_height=5.625
    )
    surface(scene)
    scene.sprite(
        "canopy",
        asset_id="canopy",
        pos=(0, 0, -0.9),
        size=SIZE,
    )
    for i in range(3):
        scene.sprite(
            f"layer{i}",
            asset_id=f"layer{i}",
            pos=(0, 0, -0.8 + i / 10),
            size=SIZE,
        )
    scene.player(
        "keeper",
        pos=point(690, 507, 1),
        speed=3.1,
        asset_id="keeper",
        color=(1, 1, 1, 1),
        size=(0.76, 0.988),
        half_extents=(0.2, 0.21),
    )
    scene.bounds(
        "trail", min_xy=(-7.4, -4.1), max_xy=(7, 4.2)
    )
    for i, (x, y, w, h) in enumerate(
        [
            (320, 192, 650, 430),
            (1300, 765, 840, 410),
            (1460, 410, 500, 140),
            (810, 120, 300, 265),
            (211, 660, 350, 245),
            (716, 837, 395, 235),
            (1580, 212, 205, 425),
            (1120, 440, 270, 55),
        ]
    ):
        name = f"barrier{i}"
        scene.spatial_entity(name, pos=point(x, y))
        scene.attach_wall(
            name, half_extents=(w / 167.2, h / 167.2)
        )

    sun = daylight(scene)
    companion(scene)
    shadows(scene)
    sparks(scene)
    seasons(scene, sun)

    game = b.project("Frostlight", schema_version=2)
    for asset in (
        "terrain",
        "canopy",
        "relief",
        "spark",
        "keeper",
        "layer0",
        "layer1",
        "layer2",
        "aster",
        "iris",
        "buttercup",
        "maple",
        "ochre",
        "copper",
        "rain",
        "puddle",
    ):
        game.sprite_asset(
            asset, f"assets/{asset}.png"
        )
    soundtrack(game)
    return game.scene(scene, initial=True).build()


if __name__ == "__main__":
    model = project()
    output = ROOT / "project.json"
    model.synthesize(output)
    output.write_bytes(
        output.read_text(encoding="utf-8").encode()
    )
    model.synthesize(
        ROOT / "project.pb", format="proto"
    )
