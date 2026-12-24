<?php
// Records what doctrine/phpcr-odm answers for tests/recorded_test.rs, on
// SQLite in memory.
//
// A scenario of oracle/recorders/scenarios.json is a list of steps: an
// operation and its arguments. "$name" is a variable, {"@date": "…"} a
// DateTime and {"@collection": […]} an ArrayCollection. A model class has
// its name below Doctrine\Tests\Models. The answer of a step is a text, with
// the events that it dispatched.
//
// Upstream: none

ini_set('display_errors', 'stderr');
error_reporting(E_ALL & ~E_DEPRECATED & ~E_WARNING & ~E_NOTICE);
date_default_timezone_set('UTC');
$loader = require '/opt/oracle/vendor/autoload.php';
$loader->setPsr4('Doctrine\\Tests\\', '/work/upstream/doctrine/phpcr-odm/tests/Doctrine/Tests/');

use Doctrine\Common\Collections\ArrayCollection;
use Doctrine\Common\Collections\Collection;
use Doctrine\Common\EventArgs;
use Doctrine\DBAL\DriverManager;
use Doctrine\ODM\PHPCR\Configuration;
use Doctrine\ODM\PHPCR\DocumentManager;
use Doctrine\ODM\PHPCR\Event;
use Doctrine\ODM\PHPCR\Mapping\Driver\AttributeDriver;
use Doctrine\ODM\PHPCR\NodeTypeRegistrator;
use Doctrine\ODM\PHPCR\Query\Query;
use Doctrine\ODM\PHPCR\Tools\Console\Command as Commands;
use Doctrine\ODM\PHPCR\Tools\Console\Helper\DocumentManagerHelper;
use Doctrine\ODM\PHPCR\Translation\LocaleChooser\LocaleChooser;
use Jackalope\RepositoryFactoryDoctrineDBAL;
use Jackalope\Transport\DoctrineDBAL\RepositorySchema;
use PHPCR\NodeInterface;
use PHPCR\PropertyType;
use PHPCR\SessionInterface;
use PHPCR\SimpleCredentials;
use PHPCR\Util\Console\Helper\PhpcrConsoleDumperHelper;
use Symfony\Component\Console\Application;
use Symfony\Component\Console\Helper\HelperSet;
use Symfony\Component\Console\Helper\QuestionHelper;
use Symfony\Component\Console\Tester\ApplicationTester;

const TEXT = JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE;
const MODELS = 'Doctrine\\Tests\\Models\\';
const EVENTS = [
    Event::prePersist, Event::preRemove, Event::preUpdate, Event::preMove, Event::postRemove,
    Event::postPersist, Event::postUpdate, Event::postMove, Event::postLoad, Event::preFlush,
    Event::postFlush, Event::endFlush, Event::onFlush, Event::onClear, Event::postLoadTranslation,
    Event::preCreateTranslation, Event::preUpdateTranslation, Event::preRemoveTranslation,
    Event::postRemoveTranslation,
];

/** Times of now and random identifiers have no fixed text. */
function mask(string $text): string
{
    $text = preg_replace('/20(2[4-9]|[3-9]\d)-\d\d-\d\dT[\d:.]+(Z|[+-]\d\d:\d\d)/', 'NOW', $text);

    $text = preg_replace('/, called in .* on line \d+$/', '', $text);
    $text = preg_replace('/@[0-9a-f]{32}/', '@HASH', $text);

    return preg_replace('/(?!00000000)[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/', 'UUID', $text);
}

/** "%Name" is the class of a model. */
function model(mixed $text): mixed
{
    return is_string($text) && str_starts_with($text, '%') ? MODELS.substr($text, 1) : $text;
}

final class Runner
{
    private DocumentManager $dm;
    private array $variables = [];
    public array $events = [];
    private $connection;

    public function __construct()
    {
        $this->connection = DriverManager::getConnection(['driver' => 'pdo_sqlite', 'memory' => true]);
        (new RepositorySchema([], $this->connection))->reset();
        $config = new Configuration();
        $config->setMetadataDriverImpl(new AttributeDriver(['/work/upstream/doctrine/phpcr-odm/tests/Doctrine/Tests/Models']));
        $number = 0;
        $config->setUuidGenerator(static function () use (&$number) {
            return sprintf('00000000-0000-4000-8000-%012d', ++$number);
        });
        $this->dm = DocumentManager::create($this->session(), $config);
        $this->dm->getPhpcrSession()->getRootNode()->addNode('functional');
        $this->dm->getPhpcrSession()->save();
        $this->dm->getEventManager()->addEventListener(EVENTS, $this);
    }

    public function __call(string $event, array $arguments): void
    {
        [$args] = $arguments;
        $object = method_exists($args, 'getObject') ? ' '.$this->showObject($args->getObject()) : '';
        $this->events[] = $event.$object.match (true) {
            $args instanceof Event\PreUpdateEventArgs => ' '.$this->showChanges($args),
            $args instanceof Event\MoveEventArgs => ' '.$args->getSourcePath().' => '.$args->getTargetPath(),
            default => '',
        };
    }

    private function showChanges(Event\PreUpdateEventArgs $args): string
    {
        $changes = [];
        foreach (array_keys($args->getDocumentChangeSet()['fields'] ?? $args->getDocumentChangeSet()) as $field) {
            $changes[] = $field;
        }

        return implode(',', $changes);
    }

    private function session(): SessionInterface
    {
        $repository = (new RepositoryFactoryDoctrineDBAL())->getRepository(['jackalope.doctrine_dbal_connection' => $this->connection]);
        $session = $repository->login(new SimpleCredentials('admin', ''), 'default');
        (new NodeTypeRegistrator())->registerNodeTypes($session);

        return $session;
    }

    private function value(mixed $value): mixed
    {
        if (is_string($value) && str_starts_with($value, '$')) {
            return $this->variables[substr($value, 1)];
        }
        if (!is_array($value)) {
            return $value;
        }
        if (isset($value['@date'])) {
            return new DateTime($value['@date']);
        }
        if (isset($value['@collection'])) {
            return new ArrayCollection(array_map($this->value(...), $value['@collection']));
        }

        return array_map($this->value(...), $value);
    }

    private function showObject(object $object): string
    {
        $name = str_replace(MODELS, '', $object::class);
        $id = $this->dm->getUnitOfWork()->contains($object) ? $this->dm->getUnitOfWork()->getDocumentId($object) : '';

        return "$name($id)";
    }

    private function show(mixed $value): string
    {
        return match (true) {
            is_string($value) => json_encode($value, TEXT),
            null === $value, is_scalar($value) => strtolower(var_export($value, true)),
            is_resource($value) => 'Stream('.json_encode(stream_get_contents($value), TEXT).')',
            is_array($value) => $this->showItems($value),
            $value instanceof Collection => 'Collection'.$this->showItems($value->toArray()),
            $value instanceof DateTimeInterface => $value->format('Y-m-d\TH:i:s.vP'),
            $value instanceof NodeInterface => 'Node('.$value->getPath().')',
            default => $this->showObject($value),
        };
    }

    private function showItems(array $items): string
    {
        $texts = [];
        foreach ($items as $key => $item) {
            $texts[] = "$key: ".$this->show($item);
        }

        return '['.implode(', ', $texts).']';
    }

    /** The nodes below a path, as another session reads them. */
    private function dump(NodeInterface $node): string
    {
        $lines = [$node->getPath()];
        $properties = $node->getProperties()->getArrayCopy();
        ksort($properties);
        foreach ($properties as $name => $property) {
            $value = $property->isMultiple() ? $property->getString() : [$property->getString()];
            $value = implode(' | ', $value);
            $lines[] = '  '.$name.($property->isMultiple() ? '[]' : '').' '.PropertyType::nameFromValue($property->getType()).' '.$value;
        }
        foreach ($node->getNodes() as $child) {
            $lines[] = $this->dump($child);
        }

        return implode("\n", $lines);
    }

    private function query(array $calls): Query
    {
        $node = $this->dm->createQueryBuilder();
        $builder = $node;
        foreach ($calls as $call) {
            $method = array_shift($call);
            $node = $node->$method(...array_map(fn ($argument) => $this->value(model($argument)), $call));
        }

        return $builder->getQuery();
    }

    private function command(string $name, array $input): string
    {
        $helper = new DocumentManagerHelper(null, $this->dm);
        $application = new Application();
        $application->setAutoExit(false);
        $application->setCatchExceptions(false);
        $application->setHelperSet(new HelperSet([
            'phpcr' => $helper,
            'dm' => $helper,
            'question' => new QuestionHelper(),
            'phpcr_console_dumper' => new PhpcrConsoleDumperHelper(),
        ]));
        $application->addCommands([
            new Commands\DocumentMigrateClassCommand(),
            new Commands\DocumentConvertTranslationCommand(),
            new Commands\InfoDoctrineCommand(),
            new Commands\RegisterSystemNodeTypesCommand(),
        ]);
        $tester = new ApplicationTester($application);
        $code = $tester->run(['command' => $name] + $input, ['interactive' => false]);
        $lines = explode("\n", $tester->getDisplay(true));
        if ('doctrine:phpcr:mapping:info' === $name) {
            sort($lines);
        }

        return $code.' '.implode("\n", $lines);
    }

    public function run(string $operation, array $arguments): string
    {
        $dm = $this->dm;
        $unit = $dm->getUnitOfWork();
        $class = static fn (?string $name) => null === $name ? null : MODELS.$name;
        if (!in_array($operation, ['new', 'find', 'findTranslation', 'reference', 'repository', 'query', 'command'], true)) {
            $arguments = array_map($this->value(...), $arguments);
        }
        $a = $arguments;
        switch ($operation) {
            case 'new':
                $object = new ($class($a[1]))();
                foreach ($a[2] ?? [] as $field => $value) {
                    $object->$field = $this->value($value);
                }
                $this->variables[$a[0]] = $object;

                return 'ok';
            case 'set':
                $a[0]->{$a[1]} = $a[2];

                return 'ok';
            case 'get':
                return $this->show($a[0]->{$a[1]});
            case 'let':
                $this->variables[$a[0]] = $a[1]->{$a[2]};

                return $this->show($this->variables[$a[0]]);
            case 'call':
                return $this->show($a[0]->{$a[1]}(...array_slice($a, 2)));
            case 'persist':
            case 'remove':
            case 'refresh':
            case 'detach':
            case 'move':
            case 'reorder':
            case 'bindTranslation':
            case 'removeTranslation':
            case 'initializeObject':
                $dm->$operation(...$a);

                return 'ok';
            case 'flush':
            case 'clear':
            case 'close':
                $dm->$operation();

                return 'ok';
            case 'contains':
            case 'isDocumentTranslatable':
                return $this->show($dm->$operation($a[0]));
            case 'locales':
                return $this->show($dm->getLocalesFor($a[0], $a[1] ?? false));
            case 'chooser':
                $dm->setLocaleChooserStrategy(new LocaleChooser($a[0], $a[1]));

                return 'ok';
            case 'state':
                return $this->show($unit->getDocumentState($a[0]));
            case 'children':
                return $this->show($dm->getChildren(...$a));
            case 'referrers':
                return $this->show($dm->getReferrers($a[0], $a[1] ?? null, $a[2] ?? null));
            case 'find':
                $this->variables[$a[0]] = $dm->find($class($a[1]), $a[2]);

                return $this->show($this->variables[$a[0]]);
            case 'findTranslation':
                $this->variables[$a[0]] = $dm->findTranslation($class($a[1]), $a[2], $a[3], $a[4] ?? true);

                return $this->show($this->variables[$a[0]]);
            case 'reference':
                $this->variables[$a[0]] = $dm->getReference($class($a[1]), $a[2]);

                return $this->show($this->variables[$a[0]]);
            case 'repository':
                $method = $a[1];

                return $this->show($dm->getRepository($class($a[0]))->$method(...array_map($this->value(...), array_slice($a, 2))));
            case 'escape':
                return $this->show($dm->escapeFullText($a[0]));
            case 'quote':
                return $this->show($dm->quote($a[0], $a[1]));
            case 'query':
                $query = $this->query($a[0]);

                return $query->getStatement()."\n".implode(', ', array_keys($query->execute()->toArray()));
            case 'command':
                return $this->command($a[0], array_map(model(...), $a[1]));
            case 'dump':
                return $this->dump($this->session()->getNode('/functional'));
        }

        throw new LogicException("Unknown operation $operation");
    }
}

$out = [];
foreach (json_decode(file_get_contents(__DIR__.'/scenarios.json'), true, 512, JSON_THROW_ON_ERROR) as $name => $steps) {
    $runner = new Runner();
    foreach ($steps as $step) {
        $runner->events = [];
        try {
            $answer = $runner->run($step[0], array_slice($step, 1));
        } catch (Throwable $e) {
            $answer = '!'.$e::class.': '.$e->getMessage();
        }
        $record = ['step' => $step, 'answer' => mask($answer)];
        if ($runner->events) {
            $record['events'] = array_map(mask(...), $runner->events);
        }
        $out[$name][] = $record;
    }
}

$lines = [];
foreach ($out as $name => $records) {
    $lines[] = json_encode($name, TEXT).": [\n".implode(",\n", array_map(static fn ($record) => json_encode($record, TEXT | JSON_THROW_ON_ERROR), $records))."\n]";
}
echo "{\n", implode(",\n", $lines), "\n}\n";
