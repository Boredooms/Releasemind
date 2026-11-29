import { lazy, Suspense, type ComponentType } from 'react'
import { Navigate, Route, Routes, useLocation } from 'react-router-dom'
import { useAuth } from '@clerk/react'
import { AppShell } from '@/components/shell/AppShell'
import { LoadingState } from '@/components/states'

const page = <M extends object>(loader: () => Promise<M>, name: keyof M) =>
  lazy(async () => ({ default: (await loader())[name] as unknown as ComponentType }))

const Landing = page(() => import('@/pages/marketing/Landing'), 'Landing')
const FeaturesPage = page(() => import('@/pages/marketing/Features'), 'Features')
const Login = page(() => import('@/pages/auth/AuthPages'), 'Login')
const Register = page(() => import('@/pages/auth/AuthPages'), 'Register')
const ForgotPassword = page(() => import('@/pages/auth/AuthPages'), 'ForgotPassword')
const AcceptInvitation = page(() => import('@/pages/auth/AuthPages'), 'AcceptInvitation')
const CommandCenter = page(() => import('@/pages/CommandCenter'), 'CommandCenter')
const Organizations = page(() => import('@/pages/Organizations'), 'Organizations')
const Projects = page(() => import('@/pages/Projects'), 'Projects')
const ProjectOverview = page(() => import('@/pages/Projects'), 'ProjectOverview')
const Releases = page(() => import('@/pages/releases/Releases'), 'Releases')
const NewRelease = page(() => import('@/pages/releases/NewRelease'), 'NewRelease')
const ReleaseDetail = page(() => import('@/pages/releases/ReleaseDetail'), 'ReleaseDetail')
const ReleaseTimeline = page(() => import('@/pages/releases/ReleaseDetail'), 'ReleaseTimeline')
const Approvals = page(() => import('@/pages/Approvals'), 'Approvals')
const ApprovalDetail = page(() => import('@/pages/Approvals'), 'ApprovalDetail')
const Decisions = page(() => import('@/pages/Decisions'), 'Decisions')
const Incidents = page(() => import('@/pages/Incidents'), 'Incidents')
const IncidentDetail = page(() => import('@/pages/Incidents'), 'IncidentDetail')
const Audit = page(() => import('@/pages/Audit'), 'Audit')
const Observatory = page(() => import('@/pages/Observatory'), 'Observatory')
const ObservatoryDetail = page(() => import('@/pages/Observatory'), 'ObservatoryDetail')
const Integrations = page(() => import('@/pages/Integrations'), 'Integrations')
const GithubIntegration = page(() => import('@/pages/Integrations'), 'GithubIntegration')
const FlagsmithIntegration = page(() => import('@/pages/Integrations'), 'FlagsmithIntegration')
const Settings = page(() => import('@/pages/Settings'), 'Settings')
const Profile = page(() => import('@/pages/Settings'), 'Profile')
const Team = page(() => import('@/pages/Settings'), 'Team')
const Roles = page(() => import('@/pages/Settings'), 'Roles')
const ApiKeys = page(() => import('@/pages/ApiKeys'), 'ApiKeys')
const Flagsmith = page(() => import('@/pages/FlagsmithPages'), 'Flagsmith')
const Features = page(() => import('@/pages/FlagsmithPages'), 'Features')
const FeatureDetail = page(() => import('@/pages/FlagsmithPages'), 'FeatureDetail')
const Segments = page(() => import('@/pages/FlagsmithPages'), 'Segments')
const SegmentDetail = page(() => import('@/pages/FlagsmithPages'), 'SegmentDetail')
const RolloutConfig = page(() => import('@/pages/FlagsmithPages'), 'RolloutConfig')
const Experiments = page(() => import('@/pages/Placeholders'), 'Experiments')
const ExperimentDetail = page(() => import('@/pages/Placeholders'), 'ExperimentDetail')
const Autopsy = page(() => import('@/pages/Autopsy'), 'Autopsy')
const SystemStatus = page(() => import('@/pages/SystemStatus'), 'SystemStatus')
const Memory = page(() => import('@/pages/Placeholders'), 'Memory')
const Forbidden = page(() => import('@/pages/ErrorPages'), 'Forbidden')
const ServerError = page(() => import('@/pages/ErrorPages'), 'ServerError')
const NotFound = page(() => import('@/pages/ErrorPages'), 'NotFound')

function RequireAuth({ children }: { children: React.ReactNode }) {
  const { isLoaded, isSignedIn } = useAuth()
  const loc = useLocation()
  if (!isLoaded) return <LoadingState rows={3} label="Checking session" />
  if (!isSignedIn) return <Navigate to={`/login?redirect=${encodeURIComponent(loc.pathname + loc.search)}`} replace />
  return <>{children}</>
}

export function App() {
  return (
    <Suspense fallback={<LoadingState rows={3} />}>
      <Routes>
        <Route path="/" element={<Landing />} />
        <Route path="/features" element={<FeaturesPage />} />
        <Route path="/login/*" element={<Login />} />
        <Route path="/register/*" element={<Register />} />
        <Route path="/forgot-password/*" element={<ForgotPassword />} />
        <Route path="/accept-invitation" element={<AcceptInvitation />} />
        <Route path="/403" element={<Forbidden />} />
        <Route path="/500" element={<ServerError />} />
        <Route
          path="/app"
          element={
            <RequireAuth>
              <AppShell />
            </RequireAuth>
          }
        >
          <Route index element={<CommandCenter />} />
          <Route path="organizations" element={<Organizations />} />
          <Route path="projects" element={<Projects />} />
          <Route path="projects/:projectId" element={<ProjectOverview />} />
          <Route path="releases" element={<Releases />} />
          <Route path="releases/new" element={<NewRelease />} />
          <Route path="releases/:releaseId" element={<ReleaseDetail />} />
          <Route path="releases/:releaseId/timeline" element={<ReleaseTimeline />} />
          <Route path="flagsmith" element={<Flagsmith />} />
          <Route path="flagsmith/features" element={<Features />} />
          <Route path="flagsmith/features/:featureKey" element={<FeatureDetail />} />
          <Route path="flagsmith/segments" element={<Segments />} />
          <Route path="flagsmith/segments/:segmentId" element={<SegmentDetail />} />
          <Route path="flagsmith/rollout/:releaseId" element={<RolloutConfig />} />
          <Route path="observatory" element={<Observatory />} />
          <Route path="observatory/:releaseId" element={<ObservatoryDetail />} />
          <Route path="decisions" element={<Decisions />} />
          <Route path="approvals" element={<Approvals />} />
          <Route path="approvals/:approvalId" element={<ApprovalDetail />} />
          <Route path="experiments" element={<Experiments />} />
          <Route path="experiments/:experimentId" element={<ExperimentDetail />} />
          <Route path="incidents" element={<Incidents />} />
          <Route path="incidents/:incidentId" element={<IncidentDetail />} />
          <Route path="autopsy/:releaseId" element={<Autopsy />} />
          <Route path="memory" element={<Memory />} />
          <Route path="integrations" element={<Integrations />} />
          <Route path="integrations/github" element={<GithubIntegration />} />
          <Route path="integrations/flagsmith" element={<FlagsmithIntegration />} />
          <Route path="team" element={<Team />} />
          <Route path="team/roles" element={<Roles />} />
          <Route path="settings/api-keys" element={<ApiKeys />} />
          <Route path="audit" element={<Audit />} />
          <Route path="settings" element={<Settings />} />
          <Route path="settings/profile" element={<Profile />} />
          <Route path="system" element={<SystemStatus />} />
          <Route path="*" element={<NotFound />} />
        </Route>
        <Route path="*" element={<NotFound />} />
      </Routes>
    </Suspense>
  )
}
