from unittest.mock import patch

import pytest

from analyzer import _compute_stats, analyze_telematics
from models import AccelReading, DriverReport, GPSPoint, TelematicsLog


def make_log(speeds: list[float] = None, accels: list[tuple] = None) -> TelematicsLog:
    gps = [
        GPSPoint(lat=40.7, lon=-74.0, speed_kmh=s, timestamp="2024-01-01T00:00:00")
        for s in (speeds or [60.0])
    ]
    accelerometer = [
        AccelReading(x=x, y=y, z=z, timestamp="2024-01-01T00:00:00")
        for x, y, z in (accels or [(0.0, 0.0, 1.0)])
    ]
    return TelematicsLog(driver_id="d1", trip_id="t1", gps=gps, accelerometer=accelerometer)


def test_compute_stats_normal():
    stats = _compute_stats(make_log(speeds=[60.0]))
    assert stats["max_speed_kmh"] == 60.0
    assert stats["speeding_events"] == 0
    assert stats["crash_threshold_exceeded"] is False


def test_compute_stats_speeding():
    stats = _compute_stats(make_log(speeds=[60.0, 150.0, 90.0]))
    assert stats["speeding_events"] == 1
    assert stats["max_speed_kmh"] == 150.0


def test_compute_stats_hard_braking():
    stats = _compute_stats(make_log(accels=[(-0.5, 0.0, 1.0)]))
    assert stats["hard_braking_events"] == 1


def test_compute_stats_crash_threshold():
    stats = _compute_stats(make_log(accels=[(5.0, 5.0, 5.0)]))
    assert stats["crash_threshold_exceeded"] is True


@pytest.mark.asyncio
async def test_analyze_openai_provider(monkeypatch):
    mock_report = DriverReport(score=80, risk_level="low", crash_detected=False, summary="Good trip.")
    monkeypatch.setenv("LLM_PROVIDER", "openai")

    async def mock_openai(prompt: str) -> DriverReport:
        return mock_report

    with patch("analyzer._call_openai", new=mock_openai):
        result = await analyze_telematics(make_log())

    assert result.score == 80
    assert result.risk_level == "low"


@pytest.mark.asyncio
async def test_analyze_gemini_provider(monkeypatch):
    mock_report = DriverReport(score=45, risk_level="medium", crash_detected=False, summary="Moderate.")
    monkeypatch.setenv("LLM_PROVIDER", "gemini")
    monkeypatch.setenv("GEMINI_API_KEY", "fake")

    def mock_gemini(prompt: str) -> DriverReport:
        return mock_report

    with patch("analyzer._call_gemini", new=mock_gemini):
        result = await analyze_telematics(make_log())

    assert result.risk_level == "medium"
