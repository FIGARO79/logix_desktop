# Manual de Usuario — Logix Desktop Portable

Guía operativa completa para el uso de **Logix Desktop Portable**, sistema autónomo de gestión de almacén (WMS) con soporte local, impresión térmica ZPL y replicación en red multiterminal.

---

## 1. Inicio de Sesión, Navegación y Pestañas

### 1.1 Acceso al sistema
- **Iniciar sesión**: ingrese su **Usuario** y **Contraseña** en la pantalla de acceso. Si marca *Recordar usuario*, el sistema conservará su nombre de usuario para el siguiente inicio.
- **Registro de nuevos operadores**: desde la pantalla de acceso puede solicitar una cuenta; un administrador deberá aprobarla y asignarle permisos en **Gestión de Usuarios** antes de poder operar.

### 1.2 Interfaz de escritorio y pestañas
- **Panel lateral (Sidebar)** y **Menú superior**: permiten abrir cualquier módulo autorizado.
- **Sistema de pestañas múltiples**: cada módulo se abre en su propia pestaña manteniendo su estado (filtros, búsquedas o formularios sin perder datos al cambiar de vista).
  - Haga clic sobre una pestaña para cambiar de vista, arrástrela para reordenarla o pulse `✕` para cerrarla.
- **Panel principal (Dashboard)**: muestra accesos directos a los módulos habilitados. Puede reordenar las tarjetas arrastrándolas y usar **Restablecer Orden** si desea volver al orden original.
- **Copiar y pegar entre pestañas**: puede seleccionar códigos de ítems, ubicaciones o referencias con el mouse, copiar (`Ctrl+C`) y pegar (`Ctrl+V`) en otra pestaña.
- **Ayuda rápida (`F1`)**: abre el centro de ayuda/atajos dentro de la aplicación.

---

## 2. Principal

### 2.1 Consultar Stock (`/stock`)
Permite consultar en tiempo real el inventario catalogado del almacén:
1. Escriba el **Código de Ítem**, **Descripción** o **Ubicación (Bin)** en el buscador (o escanee un código de barras/GS1).
2. Visualice la ubicación principal, ubicaciones adicionales, cantidad en sistema, peso unitario, clasificación `ABC` / `SIC` y costo unitario.
3. Si el código corresponde a un reemplazo (*Superseded*), el sistema mostrará la referencia correspondiente.

---

## 3. Operaciones Inbound (Recepción)

### 3.1 Recepción (`/inbound`)
Módulo para registrar la entrada física de mercancía contra una Import Reference (I.R.), Waybill y Reporte 280 / PO:
1. **Identificación del envío**: ingrese o seleccione la **Import Reference (I.R.)** y el **Waybill** (si ingresa uno, el sistema intenta autocompletar el otro desde `po_lookup`).
2. **Escaneo / búsqueda del ítem**: escriba o escanee el código de barras (soporta códigos GS1/multicampo). El sistema mostrará:
   - Descripción, peso, ubicación base (respetando la última reubicación activa si ya se movió en recepción).
   - **Cantidad esperada** (priorizando el Reporte 280 y usando PO como respaldo) y desglose por GRN.
   - **Sugerencia de Slotting**: si el ítem no tiene ubicación física o su ubicación actual es subóptima, el sistema sugiere un Bin óptimo según reglas de zona, peso y rotación.
   - **Alertas XDock (Cross-Docking)**: si el ítem tiene reservas para clientes, muestra el total reservado, la cantidad pendiente por recibir y los clientes pendientes descontados secuencialmente.
3. **Registro**: ingrese la **Cantidad Recibida**, confirme o modifique la **Ubicación Reubicada** y pulse **Guardar**.
4. **Impresión de etiqueta**: pulse **Imprimir** (o active impresión automática al escanear/confirmar en *Configuración de Impresión*). Si está en modo silencioso ZPL, enviará la etiqueta directo a la impresora térmica; si falla, abrirá el diálogo estándar.
5. **Sincronización de red**: en entornos compartidos, use el botón de sincronización para transmitir y recibir los registros de Inbound entre terminales.

### 3.2 Conciliación (`/reconciliation`)
Cruza lo esperado en el **Reporte 280** frente a lo recibido físicamente en **Recepción**, línea por línea:
1. **Filtros**: filtre por **I.R.**, **GRN**, **Operador**, búsqueda de texto libre, **Solo con Diferencias** o **Sin Diferencias**.
2. **Distribución en cascada**: cuando un mismo ítem aparece en múltiples GRNs o líneas de una misma I.R., la cantidad física recibida se reparte secuencialmente sin duplicar conteos ni diferencias.
3. **Justificar o rectificar una línea**: haga clic en editar sobre una fila para registrar el **Motivo de Discrepancia**, **Observación del Operador** o rectificar la cantidad recibida. Los borradores se guardan automáticamente.
4. **Guardar Conciliación (Snapshot)**: pulse **Guardar Conciliación** para congelar una instantánea permanente de la GRN/I.R. con notas de cierre. Puede consultar, reabrir o exportar snapshots previos desde **Historial**.
5. **Exportar a Excel**: descarga la vista filtrada (incluyendo `Import Ref`, `Waybill`, `GRN`, `Línea PO`, `Código Ítem`, `Cant. Esperada`, `Cant. Recibida`, `Diferencia`, motivos y `Operador`).

### 3.3 Registros (`/view_logs`)
Consulta histórica y gestión de todos los logs de recepción:
- Permite visualizar, filtrar, exportar a CSV/Excel y archivar lotes de recepción por fecha de versión o snapshot.

---

## 4. Operaciones Outbound (Salidas y Etiquetado)

### 4.1 Picking (`/picking`)
Auditoría y verificación física de órdenes de alistamiento:
1. Cargue o seleccione el pedido de picking.
2. Escriba o escanee cada ítem alistado y valide la cantidad contra lo solicitado.
3. Registre novedades o diferencias encontradas y guarde la auditoría del pedido.

### 4.2 Empaque (`/view_picking_audits`)
Gestión de bultos y listas de empaque (*Packing List*) de pedidos auditados:
1. Consulte las auditorías completadas y filtre por cliente o número de orden.
2. Agregue o retire paquetes/bultos, registre pesos/dimensiones y genere el despacho.
3. Imprima el **Packing List individual** o el **Packing List Consolidado** (`/shipments/print/:id`).

### 4.3 Despacho (`/shipments`)
Control de envíos y trazabilidad de despachos:
- Cree despachos agrupando órdenes/bultos, consulte el historial de múltiples entregas de un mismo pedido y genere la documentación consolidada de salida.

### 4.4 Etiquetado (`/label`)
Generación e impresión de etiquetas Sandvik (`70mm x 100mm`) con código QR:
1. Ingrese o escanee el código de ítem (el sistema carga descripción, peso unitario y ubicación).
2. Ajuste la **Cantidad por paquete** (el peso total se recalcula automáticamente).
3. Pulse **Imprimir**:
   - Si tiene activa la **Impresión silenciosa directa** en *Configuración de Impresión*, enviará el código **ZPL RAW** directo a la impresora térmica configurada.
   - Si no está activa o falla la comunicación, abrirá el diálogo de impresión estándar.

---

## 5. Control de Inventario

### 5.1 Inventario W2W (`/counts`)
Conteo general pared a pared (*Wall-to-Wall*) por etapas (`Etapa 1` a `Etapa 4`):
1. Inicie o seleccione una sesión de conteo en una **Ubicación (Bin)**.
2. Escriba o escanee cada ítem encontrado e ingrese la cantidad contada.
3. Cierre la ubicación al finalizar o reábrala desde **Edición Conteos** si necesita corregir un registro.

### 5.2 Edición Conteos (`/counts/manage`) y Conteo General (`/view_counts`)
- **Edición Conteos**: permite revisar ubicaciones abiertas/cerradas, reabrir una ubicación cerrada, editar o eliminar conteos individuales y ajustar la configuración de tolerancias y etapas del inventario.
- **Conteo General**: tablero consolidado de avance de conteo general, discrepancias por etapa (`C1..C4`), tolerancias en cantidad y valor, aprobación automática/manual y archivado histórico.

### 5.3 Plan Cíclico (`/planner`) y Diferencias (`/planner/manage_differences`)
- **Plan Cíclico**: configura los parámetros del conteo cíclico diario (meta de ítems, criterios de selección por rotación/ABC) y permite ejecutar el conteo del día (`/planner/execution`).
- **Diferencias**: consolida los ítems con diferencias en conteos cíclicos para asignar la **Causa Raíz** y realizar el seguimiento de cierre.

### 5.4 Métricas (`/inventory-dashboard`) e Históricos (`/view_counts/recordings`)
- **Métricas**: indicadores ejecutivos de exactitud de inventario, avance por etapa y valorización de diferencias.
- **Históricos**: consulta y exportación de conciliaciones y conteos archivados en fechas anteriores.

### 5.5 Ciclo Manual (`/express-audit`) y Spot Check (`/spot-check`)
- **Ciclo Manual**: auditoría rápida por ítem individual comparando el stock físico contado contra la cantidad en sistema en el momento.
- **Spot Check**: verificación puntual por ubicación o ítem con registro inmediato de diferencias y exportación de resultados.

---

## 6. Sistema y Configuración

### 6.1 Carga de Datos (`/update`)
Centraliza la importación de archivos maestros y operativos hacia la base local:
1. Arrastre o seleccione los archivos Excel/CSV (el sistema clasifica automáticamente el tipo de archivo según sus encabezados):
   - **Maestro de Inventario** (`inventory_items`: códigos, descripciones, ubicaciones, stock en sistema, costos, pesos, `SIC`).
   - **Reporte 280 / GRNs** (`grn_master_data.json`).
   - **PO Extractor / Lookup** (`po_lookup.json` y reservas XDock).
   - **Órdenes de Picking** (carga masiva para Outbound).
2. En modo red compartida, los archivos cargados se replican automáticamente a las demás terminales.

### 6.2 Adm. Inventario (`/admin/inventory`)
- Permite consultar, agregar o editar manualmente artículos del maestro, revisar ubicaciones válidas por pasillo y administrar registros base.

### 6.3 Config. Slotting (`/admin/slotting`)
Configura las reglas de ubicación óptima del almacén según el layout cargado:
1. **Pestaña *Mapa de Ubicaciones***:
   - Muestra todas las ubicaciones del layout cargado con filtros dinámicos por **BIN**, **Área/Zona**, **Pasillo** y **Nivel**.
   - Permite editar la zona, pasillo, nivel y temperatura (`Hot`, `Warm`, `Cold`) de cada bin.
   - Use **Cargar Layout** (Excel/CSV) o **Descargar Plantilla** para reemplazar el mapa completo de ubicaciones; al subirlo, los selectores y filtros se actualizan automáticamente con las áreas, pasillos y niveles del nuevo archivo.
2. **Pestaña *Parámetros de Slotting***:
   - Configure la **Jerarquía de Rotación (SIC `W, X, Y, K, L, Z, 0`)**.
   - Ajuste las reglas de zona: palabras clave de **Cantilever**, peso máximo y zona de **Minutería**, peso mínimo y niveles de **Pesados**, niveles/scores de **Alta Rotación (`W, X`)**, **Media Rotación (`Y, K`)**, **Niveles por defecto** y **Exilio (`0, Z, L`)**.
   - Defina los **Límites de mezcla (máximo de SKUs por bin)** para Minutería, Nivel 2 y otros niveles.
3. Pulse **Publicar Cambios** para guardar en disco y sincronizar la tabla `storage_locations`.

### 6.4 Ocupación Bodega (`/occupancy`)
Análisis visual de capacidad y saturación de la bodega basado en el layout cargado:
1. **Indicadores superiores**: Total de ubicaciones, capacidad ocupada, disponibles, `% de Ocupación`, SKUs activos y densidad (`SKU/Bin`).
2. **Matriz de Saturación (Nivel vs Zona)**:
   - Muestra automáticamente solo los **Niveles** y **Áreas/Zonas** reales presentes en el layout cargado, junto al conteo total de Áreas, Pasillos y Niveles.
   - Los porcentajes se calculan contra la capacidad configurada en `Config. Slotting` (límites de mezcla por zona y nivel).
3. **Detalle por Pasillo y Bin**: haga clic en cualquier celda (o en el nombre de la zona para ver todos sus niveles) y use el filtro de **Pasillo** para inspeccionar la ocupación individual de cada ubicación.

### 6.5 Gestión Usuarios (`/admin/users`) *(Solo Administradores)*
- Aprobar solicitudes de nuevos usuarios, restablecer contraseñas, eliminar cuentas y asignar permisos granulares por módulo y zonas de auditoría.

---

## 7. Configuración de Impresión Silenciosa ZPL
Accesible desde el menú superior o desde **Etiquetado**:
1. **Impresora de etiquetas**: seleccione la impresora térmica del sistema (Zebra, TSC, Honeywell, Bixolon, etc.) o deje la impresora predeterminada de Windows.
2. **Probar impresión**: envía una etiqueta ZPL de prueba directamente al spooler en modo **RAW** para verificar la comunicación física.
3. **Opciones de automatización**:
   - *Impresión silenciosa directa*: envía el ZPL sin mostrar la ventana de diálogo del sistema.
   - *Imprimir al confirmar o escanear*: dispara la etiqueta automáticamente al escanear/registrar.
4. Pulse **Guardar cambios** para conservar la preferencia en el equipo.

---

## 8. Configuración de Red Local y Multiterminal
Accesible desde el menú superior (*Configuración de red local*):
1. **Detección automática de carpeta compartida**:
   - Si el ejecutable se ubica en una carpeta de red compartida, activa automáticamente la replicación multiterminal mediante buzones de cargas y eventos.
   - Puede usar **Crear acceso directo en el Escritorio** para facilitar el arranque en cada terminal.
2. **Modo de operación**:
   - **Standalone (Uso local independiente)**: todos los registros se guardan únicamente en la base de datos SQLite local (`logix_local.db`).
   - **Servidor Central (Host)**: abre un servidor HTTP local en el puerto configurado (por defecto `8088`) y muestra las direcciones IP locales para que otras terminales se conecten.
   - **Terminal Cliente**: ingrese la IP y puerto del equipo servidor (ej. `http://192.168.1.50:8088` o `192.168.1.50:8088`), pulse **Probar** para verificar conectividad y **Guardar cambios**.
