import React, { Suspense } from 'react';
import { BrowserRouter as Router, Routes, Route, Navigate } from 'react-router-dom';
import Layout from './components/Layout';
import Login from './pages/Login';
import {
    Dashboard,
    Reconciliation,
    StockSearch,
    PickingAuditHistory,
    Inbound,
    CycleCounts,
    ExpressAudit,
    SpotCheck,
    LabelPrinting,
    Planner,
    PlannerExecution,
    PickingAudit,
    AdminLogin,
    AdminUsers,
    AdminInventory,
    SlottingConfig,
    ManageCounts,
    ViewCounts,
    EditCount,
    InboundHistory,
    Update,
    Register,
    SetPassword,
    PackingListPrint,
    CycleCountHistory,
    DashboardInventario,
    OccupancyDashboard,
    ManageCountDifferences,
    ManageCycleCountDifferences,
    Shipments,
    ConsolidatedPackingList,
    ErrorPage,
} from './utils/lazyPages';

import { hasUserPermission, isUserAdmin } from './utils/permissions';
import ReloadPrompt from './components/ReloadPrompt';

let _cachedUserRaw = null;
let _cachedUserObj = null;
const getCachedStoredUser = () => {
    const raw = localStorage.getItem('user');
    if (!raw) {
        _cachedUserRaw = null;
        _cachedUserObj = null;
        return null;
    }
    if (raw === _cachedUserRaw) return _cachedUserObj;
    _cachedUserRaw = raw;
    _cachedUserObj = JSON.parse(raw);
    return _cachedUserObj;
};

// Componente de carga (para code-splitting y procesos internos)
const LoadingFallback = () => (
    <div className="flex items-center justify-center h-screen text-[13px] font-['Segoe_UI',Tahoma,sans-serif] font-normal text-black">
        Cargando...
    </div>
);

// Protected Route Component
const ProtectedRoute = ({ children, requiredPermission }) => {
    let user;
    try {
        user = getCachedStoredUser();
    } catch (e) {
        console.error("Error parsing user data", e);
        return <Navigate to="/login" replace />;
    }
    if (!user) return <Navigate to="/login" replace />;

    const isAdmin = isUserAdmin(user);

    // Si la cuenta no está aprobada, forzar regreso al login
    if (!isAdmin && user.is_approved === false) {
        localStorage.removeItem('user');
        _cachedUserRaw = null;
        _cachedUserObj = null;
        return <Navigate to="/login" replace />;
    }

    // Verificación de permisos de módulos
    if (requiredPermission && !hasUserPermission(user, requiredPermission)) {
        return <Navigate to="/dashboard" replace />;
    }

    return children;
};

// Admin Protected Route Component
const AdminProtectedRoute = ({ children }) => {
    try {
        const user = getCachedStoredUser();
        if (!user || !isUserAdmin(user)) {
            return <Navigate to="/admin/login" replace />;
        }
    } catch (e) {
        return <Navigate to="/admin/login" replace />;
    }

    return children;
};

function App() {
    return (
        <Router future={{ v7_startTransition: true, v7_relativeSplatPath: true }}>
            <ReloadPrompt />
            <Suspense fallback={<LoadingFallback />}>
                <Routes>
                {/* Redirigir raíz a login */}
                    <Route path="/" element={<Navigate to="/login" replace />} />

                    {/* Rutas públicas */}
                    <Route path="/login" element={<Login />} />
                    <Route path="/register" element={<Register />} />
                    <Route path="/set_password" element={<SetPassword />} />

                    {/* Protected Routes wrapped in Layout */}
                    <Route element={
                        <ProtectedRoute>
                            <Layout />
                        </ProtectedRoute>
                    }>
                        <Route path="/dashboard" element={<Dashboard />} />
                        <Route path="/inbound" element={
                            <ProtectedRoute requiredPermission="inbound">
                                <Inbound />
                            </ProtectedRoute>
                        } />
                        <Route path="/label" element={
                            <ProtectedRoute requiredPermission="label">
                                <LabelPrinting />
                            </ProtectedRoute>
                        } />
                        <Route path="/stock" element={
                            <ProtectedRoute requiredPermission="stock">
                                <StockSearch />
                            </ProtectedRoute>
                        } />
                        <Route path="/view_picking_audits" element={
                            <ProtectedRoute requiredPermission="view_picking_audits">
                                <PickingAuditHistory />
                            </ProtectedRoute>
                        } />

                        <Route path="/reconciliation" element={
                            <ProtectedRoute requiredPermission="reconciliation">
                                <Reconciliation />
                            </ProtectedRoute>
                        } />
                        <Route path="/update" element={
                            <ProtectedRoute requiredPermission="update">
                                <Update />
                            </ProtectedRoute>
                        } />
                        <Route path="/counts" element={
                            <ProtectedRoute requiredPermission="counts">
                                <CycleCounts />
                            </ProtectedRoute>
                        } />
                        <Route path="/express-audit" element={
                            <ProtectedRoute requiredPermission="express_audit">
                                <ExpressAudit />
                            </ProtectedRoute>
                        } />
                        <Route path="/spot-check" element={
                            <ProtectedRoute requiredPermission="spot_check">
                                <SpotCheck />
                            </ProtectedRoute>
                        } />
                        <Route path="/counts/manage" element={
                            <ProtectedRoute requiredPermission="counts_manage">
                                <ManageCounts />
                            </ProtectedRoute>
                        } />
                        <Route path="/view_counts" element={
                            <ProtectedRoute requiredPermission="view_counts">
                                <ViewCounts />
                            </ProtectedRoute>
                        } />
                        <Route path="/counts/manage_differences" element={
                            <ProtectedRoute requiredPermission="counts_manage">
                                <ManageCountDifferences />
                            </ProtectedRoute>
                        } />
                        <Route path="/counts/edit/:id" element={
                            <ProtectedRoute requiredPermission="counts_manage">
                                <EditCount />
                            </ProtectedRoute>
                        } />
                        <Route path="/view_counts/recordings" element={
                            <ProtectedRoute requiredPermission="view_counts_recordings">
                                <CycleCountHistory />
                            </ProtectedRoute>
                        } />
                        <Route path="/inventory-dashboard" element={
                            <ProtectedRoute requiredPermission="inventory_dashboard">
                                <DashboardInventario />
                            </ProtectedRoute>
                        } />
                        <Route path="/occupancy" element={
                            <ProtectedRoute requiredPermission="occupancy">
                                <OccupancyDashboard />
                            </ProtectedRoute>
                        } />
                        <Route path="/planner" element={
                            <ProtectedRoute requiredPermission="planner">
                                <Planner />
                            </ProtectedRoute>
                        } />
                        <Route path="/planner/execution" element={
                            <ProtectedRoute requiredPermission="planner">
                                <PlannerExecution />
                            </ProtectedRoute>
                        } />
                        <Route path="/planner/manage_differences" element={
                            <ProtectedRoute requiredPermission="planner_differences">
                                <ManageCycleCountDifferences />
                            </ProtectedRoute>
                        } />
                        <Route path="/picking" element={
                            <ProtectedRoute requiredPermission="picking">
                                <PickingAudit />
                            </ProtectedRoute>
                        } />
                        <Route path="/view_logs" element={
                            <ProtectedRoute requiredPermission="view_logs">
                                <InboundHistory />
                            </ProtectedRoute>
                        } />


                        {/* Admin Routes */}
                        <Route path="/admin/login" element={<AdminLogin />} />
                        <Route path="/admin/users" element={
                            <AdminProtectedRoute>
                                <AdminUsers />
                            </AdminProtectedRoute>
                        } />
                        <Route path="/admin/inventory" element={
                            <ProtectedRoute requiredPermission="admin_inventory">
                                <AdminInventory />
                            </ProtectedRoute>
                        } />
                        <Route path="/admin/inventory/report" element={
                            <Navigate to="/admin/inventory" replace />
                        } />
                        <Route path="/admin/slotting" element={
                            <ProtectedRoute requiredPermission="admin_slotting">
                                <SlottingConfig />
                            </ProtectedRoute>
                        } />
                        <Route path="/shipments" element={
                            <ProtectedRoute requiredPermission="shipments">
                                <Shipments />
                            </ProtectedRoute>
                        } />
                        <Route path="/shipments/print/:id" element={
                            <ProtectedRoute requiredPermission="shipments">
                                <ConsolidatedPackingList />
                            </ProtectedRoute>
                        } />
                        <Route path="/packing_list/print/:id" element={
                            <ProtectedRoute requiredPermission="view_picking_audits">
                                <PackingListPrint />
                            </ProtectedRoute>
                        } />
                        <Route path="/packing_list/:id" element={
                            <ProtectedRoute requiredPermission="view_picking_audits">
                                <PackingListPrint />
                            </ProtectedRoute>
                        } />
                        <Route path="/packing_list" element={
                            <ProtectedRoute requiredPermission="picking">
                                <PackingListPrint />
                            </ProtectedRoute>
                        } />
                    </Route>

                    {/* Standalone Protected Routes (No Layout) */}
                    <Route path="/standalone/shipments/print/:id" element={
                        <ProtectedRoute>
                            <ConsolidatedPackingList />
                        </ProtectedRoute>
                    } />
                    <Route path="/standalone/packing_list/print/:id" element={
                        <ProtectedRoute>
                            <PackingListPrint />
                        </ProtectedRoute>
                    } />

                    {/* Catch-all for 404 */}
                    <Route path="*" element={<ErrorPage />} />
                </Routes>
            </Suspense>
        </Router>
    );
}

export default App;
